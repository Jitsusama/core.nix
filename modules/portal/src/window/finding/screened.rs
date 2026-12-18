//! A session with no screen of pi's asked to take one (`:Pi`). Such
//! a session is shown as its own record (record/unscreened.rs),
//! which reads well and takes his line, and takes nothing else: no
//! key of pi's, no command of its own. So he asks for pi's screen
//! for it from the window, by a command he types to its end and
//! never by a key that sends by itself.
//!
//! The node is asked on a thread of its own (node/moved.rs), and
//! the line says it is being asked, then that it was or why not in
//! the node's words. The session moves once nothing of its own is
//! out, which the node's answer doesn't wait for, and one whose
//! node never saw his own login ask doesn't move at all: neither
//! is said here, since nothing tells the window. The record stays
//! shown until its cell is opened again. A cell shown as pi's own
//! screen is asked nothing, nor is the session of a record shown
//! over another cell, whose own screen the window hasn't read.

use std::io::Write;

use terminal_kit::layout::cut;

use super::super::Window;
use super::super::recording::Whose;
use crate::node::moved::{Move, Moved};

/// The most squares of a cell's name a note of its move says.
const NAMED: usize = 24;

/// What the line opens with where the node is asked nothing.
const UNASKED: &str = "nothing asked";

impl<Out: Write> Window<Out> {
    /// Asks the node to give the session of the cell shown pi's
    /// screen, where that cell is its own record, and says so; or
    /// says why nothing is asked.
    pub(in crate::window) fn gives_it_pi_s_screen(&mut self) {
        let why = match self.page_is() {
            Some(Whose::TheWindow) => Some("these are the ostiole's messages"),
            Some(Whose::Another) => Some("open its session's own cell first"),
            None | Some(Whose::TheCell) if !self.is_its_record() => {
                Some("this cell is pi's own screen already")
            }
            None | Some(Whose::TheCell) => None,
        };
        if let Some(why) = why {
            self.modes.note = Some(vec![UNASKED.to_owned(), why.to_owned()]);
            return;
        }
        let address = self.cell.address.clone();
        let by = match self.cell.name.as_str() {
            "" => address.clone(),
            name => cut(name, NAMED),
        };
        let asking = format!("asking for pi's screen for {by}");
        // A thread that has gone asks nothing: he is told so.
        let moves = self.beheld.moves.as_ref();
        let note = if moves.is_some_and(|moves| moves.send(Move { address, by }).is_ok()) {
            vec![asking]
        } else {
            vec![
                UNASKED.to_owned(),
                "nothing here can ask its node".to_owned(),
            ]
        };
        self.modes.note = Some(note);
    }

    /// Says how asking the node went: it handed the ask on, and
    /// what shows the session once it has moved, or why it didn't,
    /// in the node's words. The journal is told either.
    pub(super) fn move_went(&mut self, went: Moved) {
        let Moved { by, went } = went;
        match went {
            Ok(()) => {
                self.journal.screen_asked(&by, None);
                let asked = format!("{by} is asked to take pi's screen");
                let then = "it does once free: :restart shows it".to_owned();
                self.modes.note = Some(vec![asked, then]);
            }
            Err(why) => {
                self.journal.screen_asked(&by, Some(&why));
                let unasked = format!("couldn't ask {by} to take pi's screen: {why}");
                self.modes.note = Some(vec![unasked]);
            }
        }
    }
}
