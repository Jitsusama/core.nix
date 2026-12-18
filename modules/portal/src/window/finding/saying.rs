//! His line said to the session he reads (`:Say` and his words): the
//! session of the cell shown, or the one whose record stands in its
//! place (recording/session.rs). A record takes nothing typed, so
//! until now reading one meant leaving it to say anything to its
//! session.
//!
//! The words go through the node as a line he typed (node/line.rs),
//! on a thread of their own: the line says its session is being
//! told, then why not where the node refused, and that it is told
//! once its session took them up, or why it didn't, as what one
//! makes of an answer of his is said (taken.rs). Nothing is said to a session the node holds no cell
//! for, of the window's own page, or past the most letters a line
//! holds, and each says so and what is left to do.

use std::io::Write;

use terminal_kit::layout::cut;

use super::super::Window;
use super::pointing::PICKED;
use super::taken;
use crate::looks::answer::Lowered;
use crate::node::line::{MOST, Say};

/// The most squares of a cell's name a note of his line says.
const NAMED: usize = 24;

/// Where a line that can't be said from here is typed instead.
const IN_ITS_CELL: &str = "type it in its cell";

/// What the line says he did by a line of his `words`.
fn did(words: &str) -> String {
    format!("said \"{}\"", cut(words, PICKED))
}

impl<Out: Write> Window<Out> {
    /// Says his `words` to the session he reads, as a line he typed
    /// in it: the node is asked on a thread of its own, and the
    /// line says its session is being told until it answers.
    pub(in crate::window) fn says_his_line(&mut self, words: &str) {
        let letters = words.chars().count();
        if letters > MOST {
            let long = format!("nothing said: {letters} letters, and {MOST} is the most");
            self.modes.note = Some(vec![long, IN_ITS_CELL.to_owned()]);
            return;
        }
        let (address, by) = match self.read_here() {
            Ok(cell) => cell,
            Err(why) => {
                self.modes.note = Some(why.to_vec());
                return;
            }
        };
        let by = if by.is_empty() { address.clone() } else { by };
        let by = cut(&by, NAMED);
        let telling = taken::telling(&by, &did(words));
        let words = words.to_owned();
        let say = Say { address, by, words };
        // A thread that has gone says nothing: he is told so.
        let says = self.beheld.says.as_ref();
        let note = if says.is_some_and(|says| says.send(say).is_ok()) {
            vec![telling]
        } else {
            vec!["nothing here can say it".to_owned(), IN_ITS_CELL.to_owned()]
        };
        self.modes.note = Some(note);
    }

    /// Says how handing a session a line of his went: the node took
    /// it, and what its session makes of it is followed, or why it
    /// didn't, in the node's words. The journal is told either, and
    /// none of his words.
    pub(super) fn said_went(&mut self, went: Lowered) {
        let Lowered { by, went, picked } = went;
        let did = did(&picked.unwrap_or_default());
        match went {
            Ok(talk) => {
                self.journal.line_said(&by, None);
                self.modes.note = Some(vec![taken::telling(&by, &did)]);
                self.beheld.followed.follows_line(talk, by, did);
                // Its session may have refused it already.
                self.says_what_became();
            }
            Err(why) => {
                self.journal.line_said(&by, Some(&why));
                let untold = format!("couldn't tell {by} you {did}: {why}");
                self.modes.note = Some(vec![untold]);
            }
        }
    }
}
