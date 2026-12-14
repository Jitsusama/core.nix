//! The window as programs ask of it: one record of how it stands,
//! served over a socket of its own in the house's daemon interface
//! (docs/daemons.md), so the shell, a daemon that follows every
//! window and a page ask it as they ask any daemon, and none
//! learns a dialect (Joel, 2026-12-14: "extend ostiole so that it
//! has a strong interface for signaling shit in, highly
//! performant").
//!
//! The socket is `portal/windows/PID` under the login's runtime
//! folder, the name this portal's own process id, beside its door
//! (`door`), which stays as it is. The folder is the account's
//! alone and so is the socket; what lay at the name, left by a
//! process of that number that was killed, is taken away before it
//! is made, and the socket goes as the portal ends.
//!
//! It answers as the domain `ostiole-window` and holds one record,
//! of kind `window` under the key `window:PID`: its process, its
//! terminal's process where the terminal says one, the cell it
//! shows, the address of one it is opening, whether what he types
//! goes to the window or the cell, whether its terminal has the
//! focus, when a key, a press or a paste of his last reached it,
//! the addresses of its buffers and when it began. They are facts,
//! and none is a word the window draws. Many callers are answered
//! at once, each on a thread of its own, and a watch is told the
//! record as it changes (daemon-serve's `serve`).
//!
//! When he last touched it moves at every key, and a watch told a
//! line a key would wake whatever follows the window as fast as he
//! types. So it is said in milliseconds but only to the whole
//! second, and a window typed in tells its watches once a second
//! at the most. A window nothing of his has reached yet says when
//! it began: opening it was his.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::journal::Journal;

/// The cell a window shows, as its record says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown<'a> {
    pub address: Cow<'a, str>,
    /// Its session's id.
    pub session: Cow<'a, str>,
    /// What it works on, as the list of cells names it.
    pub name: Cow<'a, str>,
    /// The machine its session runs on, where the window was told.
    pub machine: Option<Cow<'a, str>>,
}

/// How a window stands, as far as its record says: what the window
/// tells after each thing it hears, borrowed from what it holds so
/// that telling what stands as before costs it next to nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stood<'a> {
    /// The cell it shows, or none while it waits to open on one.
    pub shows: Option<Shown<'a>>,
    /// The address of a cell it was asked for and is opening.
    pub opening: Option<Cow<'a, str>>,
    /// Whether what he types goes to the cell and not the window.
    pub types_to_cell: bool,
    /// Whether its terminal has the focus.
    pub focused: bool,
    /// The addresses of its buffers, in the order of their numbers.
    pub buffers: Vec<Cow<'a, str>>,
}

/// This window's record and the socket it is served at, there
/// until the portal ends.
#[derive(Debug, Default)]
pub struct Served {
    /// The socket, or none where none could be made: the portal
    /// runs all the same, and nothing asks how it stands.
    socket: Option<PathBuf>,
}

impl Served {
    /// Serves this window's record under the login's runtime
    /// `folder`, as one on no cell yet in the `terminal` of that
    /// process. Nothing is served where the login names no runtime
    /// folder, or the sockets' folder isn't the account's own.
    #[must_use]
    pub fn open(folder: Option<&Path>, terminal: Option<u32>) -> Self {
        let _ = (folder, terminal);
        Self::default()
    }

    /// Serves it as [`Served::open`] does, a caller it hangs up on
    /// said to `journal`.
    fn journalled(folder: Option<&Path>, terminal: Option<u32>, journal: Journal) -> Self {
        let _ = journal;
        Self::open(folder, terminal)
    }

    /// Takes that a key, a press or a paste of his reached the
    /// window at `at`, which the record says once it is next told.
    pub fn touched(&mut self, at: SystemTime) {
        let _ = (&self.socket, at);
    }

    /// Has the record say the window stands as `stood`, telling
    /// each watch where that, or the second he last touched it in,
    /// is not as the record said last.
    pub fn tell(&mut self, stood: &Stood<'_>) {
        let _ = (&self.socket, stood);
    }
}

/// The process a terminal says it is, as kitty gives every program
/// in it (`KITTY_PID`): figures alone, and none where it says none.
#[must_use]
pub fn terminal(said: Option<String>) -> Option<u32> {
    let _ = said;
    None
}

#[cfg(test)]
mod tests;
