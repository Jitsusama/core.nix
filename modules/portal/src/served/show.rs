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
//! why, so a window that didn't move can be read back too.
//!
//! The window is told as its door tells it, the same thing heard
//! with the process the kernel names as having asked, which
//! served.rs reads by the one reading every show's asker is read
//! by. So what the window does, says on its line and writes to its
//! journal is one thing whichever socket the ask came by. Each
//! show is answered on a thread of its own, so one that waits on a
//! busy window holds up no other ask of its caller's.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use daemon_serve::asks::error;
use serde_json::{Value, json};
use who_asked::{Asker, Refused};

use super::KIND;
use crate::door::{Asked, Came, Code};
use crate::journal::Journal;
use crate::node;

/// The most letters of an address a refusal says back: a cell's
/// is a few, and one far longer is said by its start, so the words
/// stay short whatever was asked.
const NAMED: usize = 24;

/// What an ask that names no one address is told an address is.
const NO_ADDRESS: &str = "show takes one cell's address, of letters, figures, - and _ alone; \
    `mycelium sessions` lists them";

/// The asks of a window's own.
pub(super) const ASKS: &[&str] = &["show"];

/// The most shows a window holds at once, each waiting on what
/// the window says came of it. A launcher's row asks one and the
/// one address passes one on; each held is a thread of the
/// window's, so what asks without end is told to ask again and
/// holds no more of them.
pub(super) const MOST: usize = 8;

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
    // A plain address is letters of one byte each.
    let cell = match address.get(..NAMED) {
        Some(start) if address.len() > NAMED => format!("{start}\u{2026}"),
        _ => address.to_owned(),
    };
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

/// What `said`, a show refused for who asked it, is answered,
/// without its id: `by` asked it and `why` says what it is refused
/// for. The journal is told the cell it named, where it named one
/// as a cell is named, with the process that asked and why it was
/// refused: anything else it said is a refused session's to choose
/// and would read as the window's own words.
pub(super) fn refused(journal: &Journal, said: &Value, by: &Asker, why: &Refused) -> Value {
    let named = said["address"].as_str().filter(|named| node::plain(named));
    let process = by.caller.as_ref().map(|caller| caller.process);
    journal.outside(named.unwrap_or("no cell"), process, Some(&carried(why)));
    who_asked::refusal(why)
}

/// Why a show was refused for who asked it, as the journal says
/// it beside the process that asked.
fn carried(why: &Refused) -> String {
    match why {
        Refused::Unnamed => "the kernel names no process that asked".to_owned(),
        Refused::Unread(_) => "it ended or can't be read".to_owned(),
        Refused::ASessionS {
            asked,
            mark,
            carrier,
        } if carrier == asked => format!("it carries {mark}"),
        Refused::ASessionS { mark, carrier, .. } => {
            format!("process {carrier}, which started it, carries {mark}")
        }
    }
}

/// What `said`, a show the process `by` asked, is answered, without
/// its id: the window is told of it through `tell` where it names
/// one cell's address, and what the window says came of it is said.
pub(super) fn answer(said: &Value, by: Option<u32>, window: Window, tell: &dyn Fn(Asked)) -> Value {
    let refused = |code: &str, why: &str| error(&Value::Null, code, why);
    let named = said["address"].as_str();
    let Some(address) = named.filter(|address| node::plain(address)) else {
        return refused("bad-address", NO_ADDRESS);
    };
    let (answer, answered) = mpsc::channel();
    tell(Asked {
        address: address.to_owned(),
        by,
        at: Instant::now(),
        answer,
    });
    // A window that ends before it says anything says nothing in
    // time either: what asked is told the same.
    let came = match answered.recv_timeout(window.patience) {
        Ok(Ok(came)) => came,
        Ok(Err(refusal)) => {
            return refused(refusal.code.word(), &words(refusal.code, address));
        }
        Err(_) => return refused(Code::TooLate.word(), &words(Code::TooLate, address)),
    };
    let state = match came {
        Came::Shown => "shown",
        Came::Opening => "opening",
    };
    let key = format!("{KIND}:{}", std::process::id());
    json!({"shown": {"window": key, "terminal": window.terminal, "state": state}})
}
