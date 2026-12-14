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
use std::time::Duration;

use serde_json::Value;

use crate::door::{Asked, Code};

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
pub(super) fn words(_code: Code, _address: &str) -> String {
    String::new()
}

/// What `said`, a show `caller` asked, is answered, without its
/// id: the window is told of it through `tell` where it names one
/// cell's address, and what the window says came of it is said.
pub(super) fn answer(
    _said: &Value,
    _caller: &UnixStream,
    _window: Window,
    _tell: &dyn Fn(Asked),
) -> Value {
    Value::Null
}
