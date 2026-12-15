//! A line said on the row because a caller at the window's socket
//! asked for it: his launcher, of a press that raised this window
//! and brought it no cell. It is a note like any other the row
//! says, until the row's next thing or his next key, and
//! `:messages` reads it back. It takes the row from the note
//! before it, as each note does, but for the line of a cell that
//! opens: that line names the one key the window hears until the
//! cell is up, so the caller's line is said after it, in place of
//! one a caller had said after it before. A mark stands before
//! the words,
//! which are the caller's to choose, so no line a program wrote
//! reads as the window's own; a row too narrow for both sheds the
//! words and keeps the mark. Nothing else moves: the keys stay
//! whose they were, and so do the cell shown, its buffers and the
//! cursor.
//!
//! Its caller is told the line was said once the window has it on
//! its row. One heard only after its caller was told the window
//! didn't answer is said nowhere.

use std::io::Write;

use crate::door;
use crate::window::Window;

impl<Out: Write> Window<Out> {
    /// Says the line a caller asked for on the row, and says what
    /// came of it to the caller and to the journal.
    pub(super) fn says_from_outside(&mut self, line: &door::Line) {
        let late = line.at.elapsed() > door::PATIENCE;
        let came = if late {
            let code = door::Code::TooLate;
            let words = door::TOO_LATE.to_owned();
            self.journal.say_unanswered(line.by, &words);
            Err(door::Refusal { code, words })
        } else {
            self.modes.counted();
            let opens = self.opening.is_some();
            let stands = self.modes.note.take().filter(|_| opens);
            let mut note = stands.unwrap_or_default();
            let said = note.iter().position(|part| part == door::MARK);
            note.truncate(said.unwrap_or(note.len()));
            note.extend([door::MARK.to_owned(), line.words.clone()]);
            self.modes.note = Some(note);
            self.journal.said(line.by);
            Ok(())
        };
        // A caller that has given up is told nothing.
        let _ = line.answer.send(came);
    }
}
