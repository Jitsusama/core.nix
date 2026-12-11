//! What the window told him, kept so `:messages` reads it back, as
//! the same command reads his editor's back (Joel, 2026-12-11: "we
//! will want to add messages support or some such to portal to keep
//! memory of feedback messages"). A note stands on the row under
//! the bar only until the row says its next thing, and he has no
//! memory of what it said a minute ago.
//!
//! Each note is kept as it is first drawn, where the journal is
//! told of it, with when that was and the cell it was said over.
//! They are held here and nowhere else: no file, and nothing asked
//! of the node. A window closed takes them with it, as his editor
//! does, and the journal still has each.
//!
//! `:messages` shows them as a page in the cell's place, as a
//! record is shown (`recording`): the program that writes a record
//! is run with the notes as its words, on a screen every key that
//! moves over a cell's moves over, so he can scroll them, search
//! them and copy from them. His editor lists them over its command
//! line until a key is pressed; here they are a page, left as a
//! record is, since a list that a key takes away can't be searched.
//! The page is the notes as they stood when it was asked for, as
//! his editor's list is, and asking again reads them anew. The cell
//! under it is sent nothing typed over it. `:messages clear`
//! forgets them, as it does there.

use std::collections::VecDeque;
use std::io::Write;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use terminal_kit::layout::cut;

use super::Window;
use super::recording::Whose;

/// The most notes kept, the newest: more than a day of his has
/// said, and few enough to be a program's words.
const KEPT: usize = 500;

/// The most squares of a note that are kept: as many as the longest
/// the window writes, a node's refusal passed on.
const SAID: usize = 240;

/// The most squares of a cell's name a note is kept with, as a note
/// that names a cell is cut.
const NAMED: usize = 24;

/// What parts the two halves of a note, as the row parts them.
const PARTED: &str = " \u{b7} ";

/// What the row under the bar says of the page while it says
/// nothing else: what it is, and what goes back.
const SAYS: [&str; 2] = ["messages", ":q goes back"];

/// The notes the window has told him, the oldest first.
#[derive(Default)]
pub(super) struct Messages {
    /// Each as the program is given it: when it was said, in
    /// seconds since 1970 began, over which cell, and what.
    told: VecDeque<[String; 3]>,
    /// The note the row said as the last frame was drawn, which a
    /// frame that says it still doesn't say again.
    last: Option<Vec<String>>,
}

impl Messages {
    /// Keeps the `note` a frame said, drawn over the cell `named`,
    /// where the frame before didn't say it.
    fn drawn(&mut self, named: &str, note: Option<&[String]>, now: SystemTime) {
        if note == self.last.as_deref() {
            return;
        }
        self.last = note.map(<[String]>::to_vec);
        let said = note.unwrap_or_default().join(PARTED);
        if said.is_empty() {
            return;
        }
        let since = now.duration_since(UNIX_EPOCH).unwrap_or_default();
        if self.told.len() == KEPT {
            self.told.pop_front();
        }
        let when = since.as_secs().to_string();
        self.told
            .push_back([when, cut(named, NAMED), cut(&said, SAID)]);
    }

    /// The notes as a program's words, three to a note.
    pub(super) fn words(&self) -> impl Iterator<Item = String> + '_ {
        self.told.iter().flatten().cloned()
    }
}

impl<Out: Write> Window<Out> {
    /// Keeps what the row under the bar says in the frame drawn
    /// now. What it says of a page shown while it has no news is
    /// no note of anything that happened, and isn't kept. The cell
    /// is named as the bar names it, by its address where it has
    /// no name.
    pub(super) fn tells(&mut self) {
        let note = self.modes.note.as_deref();
        let news = note.filter(|note| self.record_says() != Some(note));
        let cell = &self.cell;
        let named = if cell.name.is_empty() {
            &cell.address
        } else {
            &cell.name
        };
        self.recorded.told.drawn(named, news, SystemTime::now());
        // A key typed into a cell takes a note only once it has
        // stood a while from this frame, the first he could read it
        // in (modes.rs).
        self.modes.drawn(Instant::now());
    }

    /// Shows what the window told him as a page in the place of the
    /// cell shown, or of the record over it, or forgets it all
    /// where that is what `:messages clear` asked.
    pub(super) fn messages(&mut self, clear: bool) {
        if clear {
            self.recorded.told.told.clear();
            return;
        }
        let program = self.recorded.program.iter().cloned();
        let notes = std::iter::once("--notes".to_owned()).chain(self.recorded.told.words());
        let words: Vec<String> = program.chain(notes).collect();
        if let Err(why) = self.covers(&words, SAYS, Whose::TheWindow, "", "messages") {
            self.modes
                .stand(&["couldn't show the messages", &why.to_string()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn note(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn a_note_is_kept_once_with_when_it_was_said_and_the_cell_it_was_said_over() {
        let mut told = Messages::default();
        let gate = "the gate";
        let unknown = note(&["no command foo", ":q closes"]);
        told.drawn(gate, None, at(5));
        told.drawn(gate, Some(&unknown), at(60));
        // A frame that says it still says nothing new.
        told.drawn(gate, Some(&unknown), at(61));
        told.drawn(gate, None, at(62));
        // Said again once the row had let it go, it is news again.
        told.drawn("WALK02", Some(&unknown), at(90));
        let said = "no command foo \u{b7} :q closes";
        let words = ["60", "the gate", said, "90", "WALK02", said];
        assert_eq!(told.words().collect::<Vec<_>>(), words);
    }

    #[test]
    fn the_newest_notes_are_kept_and_each_is_cut_to_what_a_row_reads() {
        let mut told = Messages::default();
        let gate = "a name ".repeat(9);
        for count in 0..=KEPT {
            let said = note(&[&format!("note {count}")]);
            told.drawn(&gate, Some(&said), at(1));
        }
        assert_eq!(told.told.len(), KEPT);
        assert_eq!(told.told[0][2], "note 1", "the oldest wasn't let go");
        assert!(told.told[0][1].chars().count() <= NAMED, "a name uncut");
        told.drawn(&gate, Some(&note(&[&"word ".repeat(200)])), at(2));
        let last = &told.told[KEPT - 1][2];
        assert!(last.chars().count() <= SAID, "a note uncut: {last}");
    }
}
