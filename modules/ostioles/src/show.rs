//! A show of a cell, passed to the window that takes it.
//!
//! A program asks the daemon to show a cell by its address, and may name
//! the window to show it in. Unnamed, it goes to a window already on that
//! cell, showing it or opening it, so nothing moves where the cell is up;
//! else to the first listed, which is the one he touched last (held.rs).
//! The window is asked on a connection of its own, at its own socket, the
//! ask it takes there (`show` with the `address` alone), and what it
//! answers is said back whole, its refusal in its own words. A socket is
//! asked only where the process that listens on it is the one its
//! window's key names (socket.rs), as it is followed only there: a
//! record is held from a watch that ended long since, and its name may
//! be another's by now. Whoever takes the show is otherwise unjudged.
//!
//! The daemon waits on nothing but the window. An ask whose address
//! doesn't read as one is refused before any window is looked for
//! (`bad-address`), as the page orders the refusals. With none open,
//! or none open as the one named, it refuses at once (`no-window`). A
//! window whose socket can't be reached has ended since it was listed
//! and is passed over for the next, and so is one that hangs up with
//! no answer and has ended, which the journal is told, since that
//! window was passed the show ([`Ended`]). One that hangs up and runs on
//! may yet show the cell: the show is refused as one unanswered in
//! time is (`too-slow`, the one code under which a window may yet
//! move) and no other window is tried, or two would move for the one
//! press. Which of the two it is, the window is asked, and only what
//! its socket says reads as its end ([`ended`]). One that takes the ask
//! and says nothing, or nothing that is an answer, is waited on a
//! little past the five seconds a window itself allows a cell, then
//! refused as `too-slow`, and no other is tried, for the same reason.
//! One that answers that it let the ask go unheard (`no-answer`), as a
//! window that is ending or still waits for another cell does, moved
//! nothing and is passed over too,
//! and its words are said back only where no other window took the
//! show. That wait is the whole show's, however many windows it tries,
//! and bounds the connecting and the asking as it does the answer, so
//! a socket that takes no connection ends it the same way.
//!
//! A show is asked by a process that waits on its own connection for
//! the answer. One that hangs up first and runs on has its show passed
//! on all the same, and reads what came of it in the window's record.
//! One that has ended by the time it is read is refused, since who it
//! was can no longer be read (../who-asked): an asker that writes its
//! show and ends is passed on or refused as the two fall out.
//!
//! No more than a few shows are passed on at once ([`AT_ONCE`]), each
//! a thread that may wait its six seconds on a window, so a program
//! that asks them as fast as it can keeps no more of the daemon
//! waiting than that. One past as many is refused at once as `busy`,
//! no window asked, and a show holds its place only while a window is
//! listed to ask: with none listed it is refused as it was, however
//! many wait. The places are one pool for every asker, so one program
//! can hold them all and have his own press told `busy` until one is
//! let go; who asks is read all the same, and a session's is refused
//! before it is given one. And a place is asked for before any window
//! is tried, so where the only windows listed have gone a show past as
//! many is told `busy` and not, as it would be with a place, that no
//! window is open: asked again in a moment it is told so.
//!
//! What a refusal of the daemon's own says back of the ask is only what
//! reads as an address or a key, so no words asked in their place are
//! said as the daemon's.

use std::io::{self, BufReader, ErrorKind};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::interface::WINDOW;
use crate::socket::{self, Line};

/// The ask that shows a cell, as the daemon takes it and as a window does.
pub const SHOW: &str = "show";

/// How long a show waits on the windows it tries, in all: a second past
/// the five a window allows a cell itself, so the first one tried has
/// its own refusal heard before this one is said. One tried after
/// another ended has what the first left.
pub const WAITS: Duration = Duration::from_secs(6);

/// How many shows are passed on at once: twice what one window holds
/// (../../portal/src/served), and far past what his presses come to.
pub const AT_ONCE: usize = 16;

/// How many shows are being passed on now, over every asker's.
#[derive(Default)]
pub struct Waiting(AtomicUsize);

/// A place among the shows passed on at once, let go as it's dropped.
pub struct Place<'a>(&'a Waiting);

impl Waiting {
    /// A place among the shows passed on at once, held until it's
    /// dropped, or none where each is taken.
    #[must_use]
    pub fn place(&self) -> Option<Place<'_>> {
        let held = self.0.fetch_add(1, Ordering::SeqCst);
        // One past as many is counted for the moment it takes to be
        // let go here, which refuses only a show come at that moment.
        let place = Place(self);
        (held < AT_ONCE).then_some(place)
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The most letters an address has, which is as many as a window
/// takes in one (../../portal/src/door.rs).
pub const LETTERS: usize = 64;

/// The code a window refuses a show by that it let go unheard, with
/// nothing of its moved, as one that is ending or still waits for
/// another cell does.
const LET_GO: &str = "no-answer";

/// How much of an address or a window's key a refusal says back: a
/// cell's address and a window's key are each a few letters, and what
/// runs longer is spoken of and not said, so the words stay short
/// whatever was asked.
const SAID_BACK: usize = 24;

/// What a show that says no address is told.
const NAMED_NONE: &str = "a show names the cell to show by its address, as {\"ask\":\"show\",\
     \"address\":\"K7QF2M\"}, and this one named none: ask again with the cell's address";

/// What a show is told whose address reads as none, which is said in
/// no refusal: it may be any words at all.
const NOT_ONE: &str = "a show names the cell to show by its address, of at most 64 letters, \
     figures, - and _, and this one's reads as none: ask again with the cell's address, which \
     `mycelium sessions` lists";

/// Answers a show `asked` of the daemon: passes it to the window that
/// takes it, of `windows` as they are listed, each at the socket of its
/// process in `sockets`, waited on for `waits`, and says what it said, or
/// refuses. The answer has no id yet, and beside it is the process of
/// the window that was asked and didn't end, where one was. It holds a
/// place of `waiting` while a window is asked, and tells `over` of each
/// window that was passed the show and ended, by its process and how its end
/// was read, and `unasked` of one that hung up on it and couldn't be
/// asked whether it runs, by its process and why.
#[must_use]
pub fn shown(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
    waiting: &Waiting,
    over: &dyn Fn(u32, Ended),
    unasked: &dyn Fn(u32, &io::Error),
) -> (Value, Option<u32>) {
    let its = |stream: &UnixStream, process: u32| socket::other_end(stream) == Some(process);
    let reads = Reads {
        its: &its,
        over,
        unasked,
    };
    passing(sockets, windows, asked, waits, waiting, &reads)
}

/// What a show reads of the windows it tries.
struct Reads<'a> {
    /// Whether a connection made to a window's socket is to the
    /// process its key names.
    its: &'a dyn Fn(&UnixStream, u32) -> bool,
    /// What is told of a window that was passed the show and ended.
    over: &'a dyn Fn(u32, Ended),
    /// What is told of a window that hung up on the show and couldn't
    /// be asked a hello, for a reason that isn't its socket saying it
    /// ended.
    unasked: &'a dyn Fn(u32, &io::Error),
}

/// Answers a show as [`shown`] does, a window's socket taken as that
/// window's where `reads` says so of the connection made to it and
/// the process its key names.
fn passing(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
    waiting: &Waiting,
    reads: &Reads,
) -> (Value, Option<u32>) {
    // What doesn't read as an address is refused here as a window
    // would refuse it, and before it's said that none is open.
    let said = asked["address"].as_str().filter(|said| !said.is_empty());
    let Some(address) = said.filter(|address| plain(address)) else {
        let why = if said.is_some() { NOT_ONE } else { NAMED_NONE };
        return (refused("bad-address", why), None);
    };
    let named = asked.get("window").filter(|named| !named.is_null());
    let tried = taking(windows, address, named);
    let cell = said_back(address).unwrap_or("the cell asked for");
    // A place is held only while a window is listed to ask, so what
    // is refused with none to try is refused however many wait.
    let _place = if tried.is_empty() {
        None
    } else if let Some(place) = waiting.place() {
        Some(place)
    } else {
        let full = format!(
            "the one address holds as many shows as it passes on at once, so the show of \
             {cell} was passed to no window: ask again in a moment"
        );
        return (refused("busy", &full), None);
    };
    let by = Instant::now() + waits;
    // The first window that let the show go, and what it said.
    let mut let_go = None;
    for window in tried {
        let Some(process) = process_of(window) else {
            continue;
        };
        let key = window["key"].as_str().and_then(said_back);
        let key = key.unwrap_or(WINDOW);
        let came = passed(
            &sockets.join(process.to_string()),
            process,
            address,
            by,
            reads.its,
        );
        let message = match &came {
            Passed::Answered(answer) if answer["error"]["code"] == LET_GO => {
                let_go.get_or_insert((answer.clone(), process));
                continue;
            }
            Passed::Answered(answer) => return (answer.clone(), Some(process)),
            Passed::Gone => continue,
            Passed::Ended(how) => {
                (reads.over)(process, *how);
                continue;
            }
            Passed::HungUp(unasked) => {
                if let Some(why) = unasked {
                    (reads.unasked)(process, why);
                }
                let message = format!(
                    "{key} was passed the show of {cell} and hung up with no answer, so the cell \
                     may yet come up in it: list the kind \"window\" to read what it shows, \
                     or ask again"
                );
                return (refused("too-slow", &message), Some(process));
            }
            Passed::Silent => format!(
                "{key} was passed the show of {cell} and said nothing for {} s, so the cell \
                 may yet come up in it: list the kind \"window\" to read what it shows, or \
                 ask again",
                waits.as_secs()
            ),
            Passed::Untaken | Passed::Unreached => format!(
                "{key} didn't take the show of {cell} within {} s, so nothing was shown: \
                 ask again, or name another window from a list of the kind \"window\"",
                waits.as_secs()
            ),
        };
        // A socket that took no connection was asked nothing, and the
        // kernel named nobody at it.
        let of = (!matches!(came, Passed::Unreached)).then_some(process);
        return (refused("too-slow", &message), of);
    }
    if let Some((answer, process)) = let_go {
        return (answer, Some(process));
    }
    let message = match (named, said_back(address)) {
        (Some(named), _) => format!(
            "no ostiole window is open as {}: list the kind \"window\" and name one of those, \
             or name none and a window on the cell, else the one touched last, takes it",
            named
                .as_str()
                .and_then(said_back)
                .unwrap_or("the one named")
        ),
        (None, Some(address)) => format!(
            "no ostiole window is open to show {address} in: open the cell in a window of \
             its own, as `ostiole {address}` does, or ask again once one is open"
        ),
        (None, None) => "no ostiole window is open to show that cell in: open the cell in \
             a window of its own, as `ostiole` and its address does, or ask again once one is \
             open"
            .to_owned(),
    };
    (refused("no-window", &message), None)
}

/// The windows a show of `address` is tried on, the first to take it
/// first: the one `named` alone where one is, else those on the cell and
/// then the rest, each as listed.
fn taking<'a>(windows: &'a [Value], address: &str, named: Option<&Value>) -> Vec<&'a Value> {
    if let Some(named) = named {
        let is_named = |window: &&Value| &window["key"] == named;
        return windows.iter().filter(is_named).collect();
    }
    let on =
        |window: &&Value| window["shows"]["address"] == address || window["opening"] == address;
    let (mut first, rest): (Vec<&Value>, Vec<&Value>) = windows.iter().partition(on);
    first.extend(rest);
    first
}

/// What came of passing a show to one window.
enum Passed {
    /// What it answered, its id taken off.
    Answered(Value),
    /// It can't be reached or is another process's socket, so it was
    /// asked nothing.
    Gone,
    /// It was passed the ask, hung up with no answer and has ended,
    /// read this way.
    Ended(Ended),
    /// It was passed the ask and hung up with no answer, and nothing
    /// says it has ended; with why, where it couldn't be asked whether
    /// it has.
    HungUp(Option<io::Error>),
    /// It took the ask and said nothing that answers it in time.
    Silent,
    /// It took the connection and not the ask, in time.
    Untaken,
    /// It took no connection in time, so whose socket it is went
    /// unasked.
    Unreached,
}

/// Whether `why` is a wait that ran out, as the kernel says one.
fn ran_out(why: &io::Error) -> bool {
    matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
}

/// Passes a show of `address` to the window of `process` at `socket`,
/// where `its` takes the socket as that window's, its answer to have
/// come by `by`.
fn passed(
    socket: &Path,
    process: u32,
    address: &str,
    by: Instant,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> Passed {
    let ask = json!({"id": 1, "ask": SHOW, "address": address});
    match put(socket, process, &ask, by, its) {
        Put::Answered(answer) => Passed::Answered(answer),
        Put::Gone => Passed::Gone,
        Put::HungUp => match ended(socket, process, by, its) {
            Ok(Some(how)) => Passed::Ended(how),
            Ok(None) => Passed::HungUp(None),
            Err(why) => Passed::HungUp(Some(why)),
        },
        Put::Silent => Passed::Silent,
        Put::Untaken => Passed::Untaken,
        Put::Unreached => Passed::Unreached,
    }
}

/// What came of putting one ask to one window, whatever the ask: a
/// show's, or a line's to say (say.rs).
pub(crate) enum Put {
    /// What it answered, its id taken off.
    Answered(Value),
    /// It can't be reached or is another process's socket, so it was
    /// asked nothing.
    Gone,
    /// It was passed the ask and hung up with no answer.
    HungUp,
    /// It took the ask and said nothing that answers it in time.
    Silent,
    /// It took the connection and not the ask, in time.
    Untaken,
    /// It took no connection in time, so whose socket it is went
    /// unasked.
    Unreached,
}

/// Puts `ask`, which goes under the id 1, to the window of `process`
/// at `socket` on a connection of its own, where `its` takes the
/// socket as that window's, its answer to have come by `by`.
pub(crate) fn put(
    socket: &Path,
    process: u32,
    ask: &Value,
    by: Instant,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> Put {
    let left = by.saturating_duration_since(Instant::now());
    let stream = match socket::reached(socket, left) {
        Ok(stream) => stream,
        Err(why) if ran_out(&why) => return Put::Unreached,
        Err(_) => return Put::Gone,
    };
    if !its(&stream, process) {
        return Put::Gone;
    }
    match socket::sent(&stream, format!("{ask}\n").as_bytes(), by) {
        Ok(()) => {}
        Err(why) if ran_out(&why) => return Put::Untaken,
        Err(_) => return Put::Gone,
    }
    let mut lines = BufReader::new(&stream);
    loop {
        let line = match socket::line(&mut lines, Some(by)) {
            Line::Said(line) => line,
            Line::Ended => return Put::HungUp,
            Line::Silent => return Put::Silent,
            // What is no answer is passed over for one: its window took
            // the ask all the same.
            Line::TooLong | Line::Unread => continue,
        };
        // A line under another id is none of this ask's, and is passed
        // over for its answer.
        if let Ok(Value::Object(mut answer)) = serde_json::from_str(&line)
            && answer.remove("id") == Some(json!(1))
        {
            return Put::Answered(Value::Object(answer));
        }
    }
}

/// How a window that hung up on a show it took was read to have ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Its socket was gone, or refused a connection.
    Refused,
    /// Its socket was another process's by then.
    Anothers,
    /// It hung up on the hello it was asked.
    HungUp,
}

/// How the window of `process` behind `socket` has ended, asked by `by`
/// of one that hung up on a show it was passed, or none where nothing says it
/// has. A socket that takes a connection doesn't say it runs: a window
/// killed outright leaves its name, and nothing here holds that what it
/// listened with goes before the connection it hung up on does, so one
/// more may be taken that nothing will answer. So the window is asked a
/// hello, which one that runs answers and one that ended hangs up on.
///
/// Only what its socket says reads as its end: a connection refused or
/// a name gone, another process at it, or the hello hung up on. One not
/// heard from in time is taken to run on, and so is one the hello
/// couldn't be asked of for any other reason, which is the error
/// answered: the daemon's own, as where it can make no socket, or the
/// window's doing, as where its socket's name is shut to the daemon.
/// Neither says the window ended, so what may yet show
/// the cell is asked of no second window.
///
/// Two readings here go past what a socket says. A name is laid and
/// taken by any program of the account, so one gone is its window's end
/// only as far as nothing else took it. And the hello's answer is read
/// as hung up on where reading it fails in any way that is no wait run
/// out (socket.rs), which on a connection made is the other end going.
fn ended(
    socket: &Path,
    process: u32,
    by: Instant,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> io::Result<Option<Ended>> {
    let refused = |why: &io::Error| {
        matches!(
            why.kind(),
            ErrorKind::ConnectionRefused | ErrorKind::NotFound
        )
    };
    let hung_up = |why: &io::Error| {
        matches!(
            why.kind(),
            ErrorKind::BrokenPipe | ErrorKind::ConnectionReset
        )
    };
    let stream = match socket::reached(socket, by.saturating_duration_since(Instant::now())) {
        Ok(stream) => stream,
        Err(why) if refused(&why) => return Ok(Some(Ended::Refused)),
        Err(why) if ran_out(&why) => return Ok(None),
        Err(why) => return Err(why),
    };
    if !its(&stream, process) {
        return Ok(Some(Ended::Anothers));
    }
    let hello = json!({"id": 1, "ask": "hello"});
    match socket::sent(&stream, format!("{hello}\n").as_bytes(), by) {
        Ok(()) => {}
        Err(why) if hung_up(&why) => return Ok(Some(Ended::HungUp)),
        Err(why) if ran_out(&why) => return Ok(None),
        Err(why) => return Err(why),
    }
    let answer = socket::line(&mut BufReader::new(&stream), Some(by));
    Ok((answer == Line::Ended).then_some(Ended::HungUp))
}

/// A refusal in the interface's shape, with no id yet.
pub(crate) fn refused(code: &str, message: &str) -> Value {
    json!({"error": {"code": code, "message": message}})
}

/// Whether `address` reads as a cell's, as a window takes one: letters,
/// figures, `-` and `_`, and no more than [`LETTERS`] of them.
fn plain(address: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
    !address.is_empty() && address.len() <= LETTERS && address.chars().all(plain)
}

/// A word of the ask as a refusal says it back, or none where it
/// doesn't read as an address or a key: letters, digits and the marks
/// a key is written with, and no more than [`SAID_BACK`] of them.
pub(crate) fn said_back(word: &str) -> Option<&str> {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || ":-_.".contains(letter);
    let reads = !word.is_empty() && word.len() <= SAID_BACK && word.chars().all(plain);
    reads.then_some(word)
}

/// The process a window's key names, which is the name of its socket.
pub(crate) fn process_of(window: &Value) -> Option<u32> {
    let named = window["key"]
        .as_str()?
        .strip_prefix(WINDOW)?
        .strip_prefix(':')?;
    crate::folder::process_of(named)
}

#[cfg(test)]
pub(crate) mod tests;
