//! A show asked at the window's own socket: the one ask of a
//! window's own in the house's interface. It does what a line at
//! its door does (door.rs), `show` and a cell's address, and says
//! more of what came of it: whether the window shows the cell as
//! it answers or has begun to open it, and a refusal by a code a
//! program reads beside words for whoever reads the answer.
//!
//! A show is his own press and nothing else's. Who asked is read
//! before the ask is (served.rs hands the reading, ../who-asked):
//! one asked by a pi session's command, or by a process that can't
//! be read, is refused in the words the one address refuses it in,
//! the window is told nothing, and the journal says who asked and
//! why, once a minute a reason (pace.rs), so a window that didn't
//! move can be read back too.
//!
//! The window is told as its door tells it, the same thing heard
//! with the process the kernel names as having asked, which
//! served.rs reads by the one reading every show's asker is read
//! by. So what the window does, says on its line and writes to its
//! journal is one thing whichever socket the ask came by. Each
//! show is answered on a thread of its own, so one that waits on a
//! busy window holds up no other ask of its caller's.
//!
//! What the window can't take as asked is told at once, each by a
//! code of its own: an address longer than a cell's is none, and
//! the window hears nothing of it; one show more than the window
//! holds at once is `busy`, so what asks without end holds no
//! more of its threads; and an ask the window lets go unheard, as
//! one that is ending or still waits for another cell does, is
//! `no-answer`, where its five seconds of silence are `too-slow`.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use daemon_serve::asks::error;
use serde_json::{Value, json};
use who_asked::{Asker, Refused};

use super::KIND;
use super::pace::{Kind, Pace, counted};
use crate::door::{self, Asked, Came, Code, Outside};
use crate::journal::Journal;

/// The most letters of an address a refusal says back: a cell's
/// is a few, and one far longer is said by its start, so the words
/// stay short whatever was asked.
const NAMED: usize = 24;

/// What an ask that names no one address is told an address is.
const NO_ADDRESS: &str = "show takes one cell's address, of at most 64 letters, figures, - and _; \
    `mycelium sessions` lists them";

/// The code of an ask the window let go unheard.
pub(super) const NO_ANSWER: &str = "no-answer";

/// The code of an ask past the most the window takes.
pub(super) const BUSY: &str = "busy";

/// Why such a show was refused, as the journal says it beside
/// the process that asked: the page's own words for the code.
pub(super) const HOLDS_ALL: &str = "this window holds eight shows unanswered already";

/// The ask's name.
pub(super) const ASK: &str = "show";

/// The most shows a window holds at once, each waiting on what
/// the window says came of it. A launcher's row asks one and the
/// one address passes one on; each held is a thread of the
/// window's, so what asks without end is told to ask again and
/// holds no more of them.
pub(super) const MOST: usize = 8;

/// How many shows a window holds unanswered, counted so that it
/// holds no more than [`MOST`].
#[derive(Clone, Debug, Default)]
pub(super) struct Held(Arc<Mutex<usize>>);

impl Held {
    /// Room for one show more, kept until what is given is
    /// dropped; none where the window holds all it takes.
    fn room(&self) -> Option<Room> {
        // A count is whole whatever thread died holding it.
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if *held >= MOST {
            return None;
        }
        *held += 1;
        Some(Room(Arc::clone(&self.0)))
    }
}

/// One show's place among those a window holds, given back as it
/// is dropped.
struct Room(Arc<Mutex<usize>>);

impl Drop for Room {
    fn drop(&mut self) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *held = held.saturating_sub(1);
    }
}

/// What a window answers a show by, beside what came of it: its
/// terminal's process, and how long it is given to say.
#[derive(Clone, Copy, Debug)]
pub(super) struct Window {
    /// Its terminal's process, where the terminal says one.
    pub terminal: Option<u32>,
    /// How long the window is given before it is said as too slow.
    pub patience: Duration,
}

/// Why a show of the cell at `address` was refused as `code`, for
/// whoever reads the answer: the socket's own words, which end on
/// a way its asker can take and stay short however long the
/// address, said by its start where it is long.
pub(super) fn words(code: Code, address: &str) -> String {
    let cell = named(address);
    match code {
        Code::NoCell => format!(
            "this window's node holds no cell at {cell}; `mycelium sessions` lists the cells it \
             holds"
        ),
        Code::NodeSilent => format!(
            "this window's node isn't answering, and the window holds no cell at {cell}; ask \
             again once it answers"
        ),
        // The window's five seconds, as its door gives it them.
        Code::TooLate => format!(
            "this window said nothing in five seconds, which is no word on {cell}: list the \
             kind \"window\" to read what it shows, or ask again"
        ),
    }
}

/// The cell at `address` as a refusal says it back: whole, or by
/// its start where it is long.
fn named(address: &str) -> String {
    // A plain address is letters of one byte each.
    match address.get(..NAMED) {
        Some(start) if address.len() > NAMED => format!("{start}\u{2026}"),
        _ => address.to_owned(),
    }
}

/// Why a show of the cell at `address` that the window let go
/// unheard is refused, for whoever reads the answer.
fn unheard(address: &str) -> String {
    let cell = named(address);
    format!(
        "this window let the show of {cell} go unanswered, as one that is ending or still \
         waits for another cell does; list the kind \"window\" to find another, or ask again"
    )
}

/// Why a show of the cell at `address` past the most the window
/// holds is refused, for whoever reads the answer.
fn words_of_full(address: &str) -> String {
    let cell = named(address);
    format!(
        "this window holds as many shows as it takes at once, so the show of {cell} was not \
         taken; ask again in a moment"
    )
}

/// What `said`, a show refused for who asked it, is answered,
/// without its id: `by` asked it and `why` says what it is refused
/// for. The journal is told the cell it named, where it named one
/// as a cell is named and no longer, with the process that asked
/// and why it was refused: anything else it said is a refused
/// session's to choose, its length too, and would read as the
/// window's own words.
///
/// The journal is told once a minute at most of each kind of
/// refusal, by `pace` as it stands at `now`, and then how many
/// like it went unsaid: what is refused can ask without end.
pub(super) fn refused(
    journal: &Journal,
    pace: &Pace,
    said: &Value,
    by: &Asker,
    why: &Refused,
    now: Instant,
) -> Value {
    if let Some(unsaid) = pace.due(kind(why), now) {
        let named = said["address"].as_str();
        let named = named.filter(|named| door::names_a_cell(named));
        let process = by.caller.as_ref().map(|caller| caller.process);
        let why = counted(&why.journalled(), unsaid);
        match named {
            Some(cell) => journal.outside(cell, process, Some(&why)),
            None => journal.no_cell(process, &why),
        }
    }
    who_asked::refusal(why)
}

/// The kind of line a show refused as `why` says is paced as.
const fn kind(why: &Refused) -> Kind {
    match why {
        Refused::Unnamed => Kind::Unnamed,
        Refused::Unread(_) => Kind::Unread,
        Refused::ASessionS { asked, carrier, .. } if *carrier == *asked => Kind::Carries,
        Refused::ASessionS { .. } => Kind::Started,
    }
}

/// Says in the journal that a show of `cell`, asked by the process
/// `by`, was refused by a window that holds all it takes: a
/// window that turns his own press away leaves a trace to read it
/// back by. Once a minute at most, by `pace` as it stands at
/// `now`, and then how many like it went unsaid: what fills a
/// window can ask on without end.
pub(super) fn turned_away(
    journal: &Journal,
    pace: &Pace,
    cell: &str,
    by: Option<u32>,
    now: Instant,
) {
    if let Some(unsaid) = pace.due(Kind::Full, now) {
        journal.outside(cell, by, Some(&counted(HOLDS_ALL, unsaid)));
    }
}

/// What `said`, a show the process `by` asked, is answered, without
/// its id: the window is told of it through `tell` where it names
/// one cell's address and the window, which holds those in `held`,
/// has room for one more, and what the window says came of it is
/// said. Where it has no room, `full` is told the cell.
pub(super) fn answer(
    said: &Value,
    by: Option<u32>,
    window: Window,
    held: &Held,
    tell: &dyn Fn(Outside),
    full: &dyn Fn(&str),
) -> Value {
    let refused = |code: &str, why: &str| error(&Value::Null, code, why);
    let named = said["address"].as_str();
    let Some(address) = named.filter(|address| door::names_a_cell(address)) else {
        return refused("bad-address", NO_ADDRESS);
    };
    // Kept until this show is answered, whatever it is answered.
    let Some(_room) = held.room() else {
        full(address);
        return refused(BUSY, &words_of_full(address));
    };
    let (answer, answered) = mpsc::channel();
    tell(Outside::Show(Asked {
        address: address.to_owned(),
        by,
        at: Instant::now(),
        answer,
    }));
    let came = match answered.recv_timeout(window.patience) {
        Ok(Ok(came)) => came,
        Ok(Err(refusal)) => {
            return refused(refusal.code.word(), &words(refusal.code, address));
        }
        // The window let the ask go and will say nothing of it: it
        // is ending, or still waits for another cell. Told at once,
        // and apart from one it took and was slow on.
        Err(RecvTimeoutError::Disconnected) => return refused(NO_ANSWER, &unheard(address)),
        Err(RecvTimeoutError::Timeout) => {
            return refused(Code::TooLate.word(), &words(Code::TooLate, address));
        }
    };
    let state = match came {
        Came::Shown => "shown",
        Came::Opening => "opening",
    };
    let key = format!("{KIND}:{}", std::process::id());
    json!({"shown": {"window": key, "terminal": window.terminal, "state": state}})
}
