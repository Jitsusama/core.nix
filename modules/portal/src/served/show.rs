//! A show asked at the window's own socket: the one ask of a
//! window's own in the house's interface. It does what a line at
//! its door does (door.rs), `show` and a cell's address, and says
//! more of what came of it: whether the window shows the cell as
//! it answers or has begun to open it, and a refusal by a code a
//! program reads beside words for whoever reads the answer.
//!
//! The window is told as its door tells it, the same thing heard
//! with the process the kernel names as having asked, so what the
//! window does, says on its line and writes to its journal is one
//! thing whichever socket the ask came by. Each show is answered
//! on a thread of its own, so one that waits on a busy window
//! holds up no other ask of its caller's.

use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use daemon_serve::asks::error;
use serde_json::{Value, json};

use super::KIND;
use crate::door::{self, Asked, Came, Code};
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

/// What `said`, a show `caller` asked, is answered, without its
/// id: the window is told of it through `tell` where it names one
/// cell's address, and what the window says came of it is said.
pub(super) fn answer(
    said: &Value,
    caller: &UnixStream,
    window: Window,
    tell: &dyn Fn(Asked),
) -> Value {
    let refused = |code: &str, why: &str| error(&Value::Null, code, why);
    let named = said["address"].as_str();
    let Some(address) = named.filter(|address| node::plain(address)) else {
        return refused("bad-address", NO_ADDRESS);
    };
    let (answer, answered) = mpsc::channel();
    tell(Asked {
        address: address.to_owned(),
        by: door::peer(caller),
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
