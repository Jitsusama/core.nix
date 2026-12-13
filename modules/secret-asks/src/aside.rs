//! Where a line goes that the journal didn't take: standard error,
//! by a write that can't wait.
//!
//! A line is sent to the journal without waiting, since it is sent
//! with the asks held, and one the journal refused was then written
//! to standard error as any line is. That write waits where standard
//! error takes no more: it is a pipe a shell reads, or the journal's
//! own stream, and a journal that refuses a line is the one least
//! likely to be reading its stream. So the line that was sent without
//! waiting waited after all, with every ask held behind it (two
//! councils, 2026-12-13).
//!
//! Asking standard error first whether it takes a line, then
//! writing as any print does, left two waits (a council,
//! 2026-12-13). Others write there too, a password manager and each
//! plain print of a daemon's own, and one of them could take the
//! room between the question and the write. And a print takes the
//! lock the standard library keeps on standard error, which a
//! thread held up part-way through a print of its own keeps. So
//! here nothing is asked and that lock is never taken: each line is
//! written once, by a write that comes back at once whatever it
//! found (`By` says how for each kind of thing standard error is).
//!
//! A line that wasn't taken is left unsaid and counted. The count
//! is said before the next line taken here, and told to the journal
//! itself once the journal takes a line again, so a keeper reads
//! that lines were lost and how many whichever of the two comes
//! back first. A daemon that is ended with lines counted takes the
//! count with it.
//!
//! A line is written whole or not at all wherever that can be
//! held: what is written at once is kept under what a pipe takes in
//! one piece. A stream or a terminal may still take part of one.
//! The rest is then left unwritten, the line counted, and the next
//! begun on a line of its own.

use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::told;

/// More than the line that says how many went unsaid comes to.
const MOST_COUNT: usize = 160;

// A line of the engine's with its level, its name and its end, and
// the count before it, stand inside what a pipe takes in one piece:
// a write of more may be taken in part and wait for the rest.
const _: () = assert!(
    told::MOST + MOST_COUNT + 64 <= libc::PIPE_BUF,
    "a line and the count said before it come to more than a pipe takes in one piece"
);

/// How a line is written so that the write can't wait, by what it
/// is written to.
enum By {
    /// A socket, as the journal's own stream is: each line is sent
    /// as a message that doesn't wait, which changes nothing for
    /// whoever else holds the socket.
    Sent,
    /// A file on a disk, which has no reader to wait on: written as
    /// it is.
    Written,
    /// A pipe or a terminal, by a description of this program's own
    /// that doesn't wait, opened beside the one it was given. Whether
    /// a write waits is a flag of the description, and the one given
    /// is shared with every other process that writes there, so the
    /// flag set on that one would make their writes fail where they
    /// waited.
    Own(File),
    /// Nothing can be written without a wait: a pipe that can't be
    /// opened again, or a thing of no kind above. Every line is
    /// counted.
    Shut,
}

impl By {
    /// How lines are written to `to`.
    fn of(to: BorrowedFd<'_>) -> By {
        let Ok(kind) = to
            .try_clone_to_owned()
            .map(File::from)
            .and_then(|same| same.metadata())
            .map(|read| read.file_type())
        else {
            return By::Shut;
        };
        if kind.is_socket() {
            By::Sent
        } else if kind.is_file() {
            By::Written
        } else if kind.is_fifo() || kind.is_char_device() {
            // The kernel opens what a descriptor is of again by its
            // name under /proc, as a description of its own. A pipe
            // nobody reads any longer can't be opened so, and is
            // shut, as a write to it would have failed.
            std::fs::OpenOptions::new()
                .write(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
                .open(format!("/proc/self/fd/{}", to.as_raw_fd()))
                .map_or(By::Shut, By::Own)
        } else {
            By::Shut
        }
    }
}

/// What lines are written to, and how.
struct Door<W> {
    to: W,
    by: By,
    /// Whether the last write was taken in part, so the next begins
    /// by ending that line.
    torn: bool,
}

impl<W: AsFd> Door<W> {
    /// Writes `whole` once, without waiting, and answers how many
    /// bytes were taken.
    fn offer(&self, whole: &[u8]) -> std::io::Result<usize> {
        let (to, sent) = match &self.by {
            By::Sent => (self.to.as_fd(), true),
            By::Written => (self.to.as_fd(), false),
            By::Own(own) => (own.as_fd(), false),
            By::Shut => return Err(std::io::ErrorKind::WouldBlock.into()),
        };
        loop {
            // SAFETY: `whole` is a slice that lives through the
            // call, given with its own length, and `to` is a
            // descriptor held open by `self`. Neither call keeps
            // the bytes past its return.
            let taken = unsafe {
                if sent {
                    libc::send(
                        to.as_raw_fd(),
                        whole.as_ptr().cast(),
                        whole.len(),
                        libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL,
                    )
                } else {
                    libc::write(to.as_raw_fd(), whole.as_ptr().cast(), whole.len())
                }
            };
            if let Ok(taken) = usize::try_from(taken) {
                return Ok(taken);
            }
            let why = std::io::Error::last_os_error();
            if why.kind() != std::io::ErrorKind::Interrupted {
                return Err(why);
            }
        }
    }
}

/// Somewhere lines are said that the journal didn't take, and how
/// many it has left unsaid since it last took one.
pub struct Aside<W> {
    /// The daemon in whose name the count is said: the lines it
    /// counts may be any of that daemon's.
    program: &'static str,
    /// Changed only with `door` held, and read without it, so a
    /// line the journal took costs no lock to learn nothing is owed.
    unsaid: AtomicUsize,
    door: Mutex<Door<W>>,
}

impl<W: AsFd> Aside<W> {
    /// Lines said to `to`, and the count of those unsaid said in the
    /// name of `program`.
    pub fn new(program: &'static str, to: W) -> Aside<W> {
        let by = By::of(to.as_fd());
        Aside {
            program,
            unsaid: AtomicUsize::new(0),
            door: Mutex::new(Door {
                to,
                by,
                torn: false,
            }),
        }
    }

    /// How many lines went unsaid since one was last taken.
    pub fn unsaid(&self) -> usize {
        self.unsaid.load(Ordering::SeqCst)
    }

    /// What is said of `unsaid` lines that weren't taken, whatever
    /// kept each from being: no room, a write that failed, a line
    /// too long to write in one piece.
    fn counted(unsaid: usize) -> String {
        let lines = if unsaid == 1 { "line" } else { "lines" };
        format!("{unsaid} {lines} the journal didn't take went unsaid on standard error")
    }

    /// Says `line`, and before it how many went unsaid, where that
    /// is taken at once; counts it unsaid where it isn't: where
    /// nothing more is taken, where the write fails, as to a pipe
    /// nobody reads any longer, where the line is longer than is
    /// written in one piece, and where only part of it was taken.
    /// It waits on nothing.
    pub fn say(&self, line: &str) {
        let mut door = self.door.lock().unwrap_or_else(PoisonError::into_inner);
        let unsaid = self.unsaid();
        let mut whole = String::new();
        if door.torn {
            whole.push('\n');
        }
        if unsaid > 0 {
            whole.push_str(&told::line_of(self.program, 4, &Self::counted(unsaid)));
            whole.push('\n');
        }
        whole.push_str(line);
        whole.push('\n');
        // One longer than a pipe takes in one piece could be taken
        // in part; none the engine makes is.
        let taken = if whole.len() <= libc::PIPE_BUF {
            door.offer(whole.as_bytes()).unwrap_or(0)
        } else {
            0
        };
        self.settle(&mut door, whole.len(), taken, unsaid);
    }

    /// Keeps what became of a write of `whole` bytes of which
    /// `taken` were, with `unsaid` lines counted before it: all of
    /// it taken, nothing is owed; else its line is counted, and a
    /// part of it taken leaves the next to end that line first.
    fn settle(&self, door: &mut Door<W>, whole: usize, taken: usize, unsaid: usize) {
        if taken == whole {
            door.torn = false;
            self.unsaid.store(0, Ordering::SeqCst);
        } else {
            door.torn = door.torn || taken > 0;
            self.unsaid.store(unsaid + 1, Ordering::SeqCst);
        }
    }

    /// Tells the journal at `journal` how many lines went unsaid,
    /// where any did, and forgets the count where the journal took
    /// that. For the moment the journal takes a line again: said
    /// only before a later line that it refused, a count was never
    /// said by a journal that came back for good. It waits on
    /// nothing.
    pub fn owed(&self, journal: &Path) {
        if self.unsaid() == 0 {
            return;
        }
        let _door = self.door.lock().unwrap_or_else(PoisonError::into_inner);
        let unsaid = self.unsaid();
        let said = told::fields_of(self.program, 4, &Self::counted(unsaid));
        if unsaid > 0 && told::send(journal, &said).is_ok() {
            self.unsaid.store(0, Ordering::SeqCst);
        }
    }
}

/// The daemon this program is, where it said.
static PROGRAM: OnceLock<&'static str> = OnceLock::new();

/// Has what goes unsaid on this program's standard error counted in
/// the name of `program`: a daemon that runs the engine inside
/// itself says its own, before its first line.
pub fn name(program: &'static str) {
    let _ = PROGRAM.set(program);
}

/// This program's standard error, and what it left unsaid.
static STANDARD_ERROR: OnceLock<Aside<std::io::Stderr>> = OnceLock::new();

/// This program's standard error, as somewhere to say a line the
/// journal didn't take. It is one for the whole program, so the
/// count of what went unsaid is one count.
pub fn standard_error() -> &'static Aside<std::io::Stderr> {
    STANDARD_ERROR.get_or_init(|| {
        Aside::new(
            PROGRAM.get().copied().unwrap_or("secret-asks"),
            std::io::stderr(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_taken_in_part_is_counted_and_the_next_begins_on_a_line_of_its_own() {
        // A stream may take part of a line where its buffer is
        // small, and a terminal where its other end reads slowly.
        // Neither is made to here: which writes a kernel takes in
        // part isn't the same from one kernel to the next. The part
        // is written by the door itself, and kept as the write of a
        // longer line that was taken so far and no further.
        let (to, from) = std::os::unix::net::UnixStream::pair().expect("a pair is made");
        let aside = Aside::new("secret-asks", to);
        {
            let mut door = aside.door.lock().expect("the door is free");
            let taken = door.offer(b"a line cut").unwrap_or(0);
            aside.settle(&mut door, 24, taken, 0);
        }
        assert_eq!(
            aside.unsaid(),
            1,
            "the lines counted unsaid once one was taken in part"
        );
        aside.say("the next");
        drop(aside);
        let mut read = String::new();
        std::io::Read::read_to_string(&mut &from, &mut read).expect("the stream is read");
        assert_eq!(
            read,
            "a line cut\n<4>secret-asks: 1 line the journal didn't take went unsaid on standard \
             error\nthe next\n",
            "what a stream holds of a line taken in part and the line said after it"
        );
    }
}
