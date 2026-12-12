//! Ctrl+V over a cell on another machine. pi pastes at Ctrl+V by
//! reading the clipboard of the machine it runs on, which for a
//! session on another machine is one Joel never copied to: the key
//! reached it and nothing was pasted, with nothing said (Joel,
//! 2026-12-12: "i'm noticing on some cells in the portal that I
//! cannot paste in screenshots, ctrl-v does nothing. we need this
//! to work regardless of where the cell is").
//!
//! So over such a cell the key is the window's: it reads the
//! clipboard of the desktop it runs on (clipboard.rs), on a thread
//! of its own, and hands the cell what pi would have put there.
//! Words go in as a paste. Whatever it can't hand over is said on
//! the row under the bar, so the key never does nothing unsaid.
//!
//! Over a cell on this machine, or in a portal that can read no
//! clipboard, the key stays the cell's, as every other key is.

use std::io::Write;
use std::sync::mpsc::Sender;

use crossterm::event::Event;
use serde_json::Value;
use terminal_kit::layout::one_line;

use super::{Told, Window};
use crate::clipboard::{self, Held, Read};
use crate::keys;
use crate::modes::Does;
use crate::shell;

/// What the row under the bar says a paste came to where it put
/// nothing in the cell, before why.
const NOTHING: &str = "nothing pasted";

/// What it says where the clipboard held nothing, in Neovim's own
/// words for `"+p` then (0.12.6), `+` being the register his
/// editor names the clipboard by.
const EMPTY: &str = "E353: Nothing in register +";

/// How a window reads the clipboard of the desktop it runs on.
pub(super) struct Clipboard {
    /// The program that reads it, or none where this portal runs
    /// on no desktop whose clipboard it can read (clipboard.rs).
    pub(super) with: Option<&'static str>,
    /// Where a read of it is asked, on a thread that waits on the
    /// program in the window's place.
    pub(super) asks: Sender<clipboard::Ask>,
}

impl Clipboard {
    /// The clipboard here, read on a thread that has the window
    /// told what each read held. A window that has closed hears
    /// nothing more.
    pub(super) fn telling(tell: &Sender<Told>) -> Self {
        let tell = tell.clone();
        let pasted = move |read| {
            let _ = tell.send(Told::Pasted(read));
        };
        Self {
            with: clipboard::here(|name| std::env::var(name).ok()),
            asks: clipboard::reading(pasted),
        }
    }
}

impl<Out: Write> Window<Out> {
    /// The machine the session of the cell shown runs on, where the
    /// node says that is another than this one: its name on one
    /// line, or nothing where its record names none.
    fn runs_afar(&self) -> Option<String> {
        let session = self.held.get(&format!("session:{}", self.cell.session))?;
        let machine = session.get("machine").and_then(Value::as_str);
        let machine = one_line(machine.unwrap_or_default()).trim().to_owned();
        shell::elsewhere(session).then_some(machine)
    }

    /// Takes Ctrl+V from a cell on another machine, where this
    /// portal can read a clipboard: pressed, it asks what the
    /// clipboard here holds, and held on or let go it does nothing
    /// more, since the cell never heard it pressed. Anywhere else
    /// the key is the cell's and is sent on, as is anything `does`
    /// that is no such key.
    pub(super) fn pasting(&mut self, does: Does) -> Option<Does> {
        let Does::Pastes { sent, pressed } = does else {
            return Some(does);
        };
        let reads = self.clipboard.with;
        let Some(with) = reads.filter(|_| self.runs_afar().is_some()) else {
            return Some(Does::Send(sent));
        };
        let address = self.cell.address.clone();
        let ask = clipboard::Ask { with, address };
        if pressed && self.clipboard.asks.send(ask).is_err() {
            // A thread that has gone reads nothing.
            let why = "the thread that reads the clipboard has gone".to_owned();
            self.modes.note = Some(vec![NOTHING.to_owned(), why]);
        }
        None
    }

    /// Hands the cell what the clipboard held when he pressed
    /// Ctrl+V over it: words, as a paste. A picture, nothing at
    /// all, or a clipboard that couldn't be read is said on the row
    /// under the bar, and so is a read that came back once another
    /// cell was shown, or this one's record, which is pasted
    /// nowhere: it was meant for the cell he pressed over, and what
    /// he can't see isn't typed into.
    pub(super) fn pasted(&mut self, read: Read) {
        let moved = read.address != self.cell.address || self.reads_a_record();
        let why = match read.held {
            _ if moved => format!("{} is no longer the cell shown", read.address),
            Ok(Held::Words(words)) => {
                let typed = keys::typed(&Event::Paste(words), self.joined.mode());
                self.joined.write(typed.unwrap_or_default());
                return;
            }
            Ok(Held::Picture { .. }) => {
                let machine = self.runs_afar().filter(|machine| !machine.is_empty());
                let machine = machine.unwrap_or_else(|| "another machine".to_owned());
                format!("a picture doesn't cross to {machine} yet")
            }
            Ok(Held::Nothing) => {
                self.modes.note = Some(vec![EMPTY.to_owned()]);
                return;
            }
            Err(why) => why,
        };
        self.modes.note = Some(vec![NOTHING.to_owned(), why]);
    }
}
