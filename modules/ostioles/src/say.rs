//! A line to say, passed to the window it names.
//!
//! A window says one line on its row for a program of his that has
//! something to tell him where he already looks, as a launcher whose
//! press raised the window and brought it no cell has (Joel's Reopen
//! of 2026-12-15, which told him nothing). The shell asks the one
//! address alone, so the daemon passes the line on: the ask a window
//! takes at its own socket (`say` with the `words` alone), on a
//! connection of its own, and what the window answers said back whole,
//! its refusal in its own words.
//!
//! A line names its window, and the daemon chooses none for it: a show
//! goes to where the cell is or to the window he touched last, and a
//! line is about one window, the one its caller raised, so said in
//! another it would tell him of a press he made elsewhere. One that
//! names none, or a window not listed, is refused at once
//! (`no-window`), and so is one whose window's socket has gone or is
//! another process's by now (socket.rs). A window just started is not
//! listed until the daemon has heard its first record, so a caller
//! names one it read from the daemon, in a show's answer or a list,
//! and never one it only knows it started. A connection the daemon
//! itself couldn't make, as where it can make no socket, reads as the
//! window's socket gone too, as it does for a show (show.rs): nothing
//! was passed, and the caller is told to list the windows, where it
//! finds the one it named still there and asks again.
//!
//! The words are passed as they were asked, read by nothing here: what
//! a row takes is its window's to say (`bad-words`), and a second
//! reading of it here would be a second rule to keep. What is no
//! string is passed too, and refused there. The journal is never told
//! them (say/told.rs). So their size is unread as well: an ask is as
//! long as daemon-serve takes a line, which the daemon holds whole
//! before it is asked here, and passing it on holds it once more for
//! as many lines as have a place, each for no longer than the one
//! wait. A window reads a line by the same bound, which what is
//! passed is under, being the ask less the window it named, and
//! refuses words a row doesn't take.
//!
//! A window that is passed the line and says nothing in the daemon's
//! wait, or hangs up with no answer, may yet say it, and is refused as
//! a show's is (`too-slow`). It isn't asked whether it runs, as a
//! show's window is: that is asked to learn whether another window
//! may be tried, and a line has no other. A window that has ended is
//! `no-window` to the next ask, once its socket takes no connection.
//!
//! No more than a few lines are passed on at once, each a thread that
//! may wait its six seconds on a window, counted apart from the shows
//! so neither keeps the other out; one past as many is `busy` at once.
//! How many lines a window takes in a minute is the window's own to
//! hold (`busy`, in its words).

use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::interface::WINDOW;
use crate::show::{Put, Waiting, process_of, put, refused, said_back};
use crate::socket;

pub mod told;

/// The ask that says a line, as the daemon takes it and as a window does.
pub const SAY: &str = "say";

/// What a line that names no window is told.
const NAMED_NONE: &str = "a say names the window that says its line by its key, as \
     {\"ask\":\"say\",\"window\":\"window:4242\",\"words\":\"Reopen brought no cell\"}, and this \
     one named none: list the kind \"window\" and name the one the line is for";

/// What a line past as many as are passed on at once is told.
const FULL: &str = "the one address holds as many lines as it passes on at once, so this line \
     was passed to no window: say it again in a moment";

/// Answers a line to say `asked` of the daemon: passes it to the window
/// it names, of `windows` as they are listed, at the socket of its
/// process in `sockets`, waited on for `waits`, and says what it said,
/// or refuses. The answer has no id yet, and beside it is the process
/// of the window that was asked, where one was. It holds a place of
/// `waiting` while the window is asked.
#[must_use]
pub fn said(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
    waiting: &Waiting,
) -> (Value, Option<u32>) {
    let its = |stream: &UnixStream, process: u32| socket::other_end(stream) == Some(process);
    said_where(sockets, windows, asked, waits, waiting, &its)
}

/// Answers a line as [`said`] does, a window's socket taken as that
/// window's where `its` says so of the connection made to it and the
/// process its key names.
fn said_where(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
    waiting: &Waiting,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> (Value, Option<u32>) {
    let Some(named) = asked.get("window").filter(|named| !named.is_null()) else {
        return (refused("no-window", NAMED_NONE), None);
    };
    let key = named.as_str().and_then(said_back);
    let not_open = || {
        let message = format!(
            "no ostiole window is open as {}, so the line was passed to none: list the kind \
             \"window\" and name one of those",
            key.unwrap_or("the one named")
        );
        (refused("no-window", &message), None)
    };
    let listed = windows.iter().find(|window| &window["key"] == named);
    let Some(process) = listed.and_then(process_of) else {
        return not_open();
    };
    let Some(_place) = waiting.place() else {
        return (refused("busy", FULL), None);
    };
    let key = key.unwrap_or(WINDOW);
    let ask = json!({"id": 1, "ask": SAY, "words": asked["words"]});
    let by = Instant::now() + waits;
    let socket = sockets.join(process.to_string());
    let (message, of) = match put(&socket, process, &ask, by, its) {
        Put::Answered(answer) => return (answer, Some(process)),
        Put::Gone => return not_open(),
        Put::HungUp => (
            format!(
                "{key} was passed the line and hung up with no answer, so the line may yet be \
                 said on its row: say it again where a line said twice does no harm"
            ),
            Some(process),
        ),
        Put::Silent => (
            format!(
                "{key} was passed the line and said nothing for {} s, so the line may yet be \
                 said on its row: say it again where a line said twice does no harm",
                waits.as_secs()
            ),
            Some(process),
        ),
        Put::Untaken => (untaken(key, waits), Some(process)),
        // A socket that took no connection was asked nothing, and the
        // kernel named nobody at it.
        Put::Unreached => (untaken(key, waits), None),
    };
    (refused("too-slow", &message), of)
}

/// What a line is told whose window, `key`, didn't take it in `waits`.
fn untaken(key: &str, waits: Duration) -> String {
    format!(
        "{key} didn't take the line within {} s, so nothing was said: say it again, or name \
         another window from a list of the kind \"window\"",
        waits.as_secs()
    )
}

#[cfg(test)]
mod tests;
