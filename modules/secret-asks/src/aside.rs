//! Where a line goes that the journal didn't take: standard error,
//! told only what it takes at once.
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
//! Here standard error is asked first whether it takes a line. Where
//! it doesn't, the line is left unsaid and counted, and the count is
//! said before the next line that goes through, so a keeper reads
//! that lines were lost and how many. A line is written whole or not
//! at all: what is written at once is held under what a pipe takes
//! in one piece.

use std::io::Write;
use std::os::fd::{AsFd, AsRawFd};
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

/// Somewhere lines are said that the journal didn't take, and how
/// many it has left unsaid since it last took one.
pub struct Aside<W> {
    to: W,
    unsaid: usize,
}

impl<W: Write + AsFd> Aside<W> {
    /// Lines said to `to`.
    pub const fn new(to: W) -> Aside<W> {
        Aside { to, unsaid: 0 }
    }

    /// How many lines went unsaid since one was last taken.
    pub const fn unsaid(&self) -> usize {
        self.unsaid
    }

    /// Says `line`, and before it how many went unsaid, where that
    /// can be written at once; counts it unsaid where it can't:
    /// where `to` takes no more, where the write fails, as to a
    /// pipe nobody reads any longer, and where the line is longer
    /// than is written in one piece. It waits on nothing.
    pub fn say(&mut self, line: &str) {
        let mut whole = String::new();
        if self.unsaid > 0 {
            let (lines, them) = if self.unsaid == 1 {
                ("line", "it")
            } else {
                ("lines", "them")
            };
            whole.push_str(&told::line(
                4,
                &format!(
                    "{} {lines} the journal didn't take went unsaid: standard error didn't \
                     take {them} either",
                    self.unsaid
                ),
            ));
            whole.push('\n');
        }
        whole.push_str(line);
        whole.push('\n');
        // One longer than a pipe takes in one piece could be taken
        // in part and wait; none the engine makes is.
        let said = whole.len() <= libc::PIPE_BUF
            && takes(&self.to)
            && self.to.write_all(whole.as_bytes()).is_ok();
        if said {
            self.unsaid = 0;
        } else {
            self.unsaid += 1;
        }
    }
}

/// Whether `to` takes a write now: a pipe with room for one piece, a
/// socket with room in its buffer. Anything that can't be asked is
/// taken as full, so a line is lost and counted rather than waited on.
fn takes(to: &impl AsFd) -> bool {
    let mut asked = libc::pollfd {
        fd: to.as_fd().as_raw_fd(),
        events: libc::POLLOUT,
        revents: 0,
    };
    // SAFETY: `asked` is one pollfd that lives through the call, and
    // the count given is one. A wait of nought returns at once.
    let heard = unsafe { libc::poll(&raw mut asked, 1, 0) };
    heard == 1 && asked.revents & libc::POLLOUT != 0
}

/// This program's standard error, and what it left unsaid.
static STANDARD_ERROR: OnceLock<Mutex<Aside<std::io::Stderr>>> = OnceLock::new();

/// Has `then` say what it will to this program's standard error.
/// One at a time, so the count of what went unsaid is one count; no
/// one waits long for a turn, since nothing said here waits.
pub fn standard_error<T>(then: impl FnOnce(&mut Aside<std::io::Stderr>) -> T) -> T {
    let mut aside = STANDARD_ERROR
        .get_or_init(|| Mutex::new(Aside::new(std::io::stderr())))
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    then(&mut aside)
}
