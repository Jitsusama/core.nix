//! Ending the cells among rows of the finder's list, as his editor
//! deletes whole lines of a buffer: `dd` takes the chosen row, or as
//! many as the count before it, and `d` the rows `V` selected. Nothing
//! is closed by either: the window asks first, once, on its line, and
//! only the next key pressed answers. Return closes what was asked
//! about; Escape keeps it and does nothing else; any other key keeps
//! it too and does what it always does. The ask stands only while the
//! list has the keys and its line is still what the line says, so
//! Return never closes a cell under words that ask something else.
//! `u` has the window bring back the cells last closed from here,
//! as his editor's `u` takes back one change (finding/bringing.rs),
//! and `.` has it ask again as the last close asked, as his editor's
//! `.` does its last change again.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent};

use super::{Does, Mode, Modes, Pressed, parts};

impl Modes {
    /// Has the window ask whether to close cells among the finder's
    /// rows: those selected, which ends the selection, or the chosen
    /// one and as many after it as make the count.
    pub(super) fn ends(&mut self, count: Option<u32>) -> Vec<Does> {
        self.rows = false;
        vec![Does::End(count.unwrap_or(1))]
    }

    /// Asks on the line, in `asks`, whether to close the cells the
    /// window names there, until his next key. Nothing is asked
    /// unless the finder's list has the keys: only a key of its own
    /// asks, and only there is Return the answer.
    pub fn asks_to_end(&mut self, asks: &[&str]) {
        if matches!(self.mode, Mode::Listed(_)) {
            let asks = parts(asks);
            self.note = Some(asks.clone());
            self.ending = Some(asks);
        }
    }

    /// Whether the line still asks whether to close cells.
    pub fn asks_an_end(&self) -> bool {
        matches!(self.mode, Mode::Listed(_)) && self.ending.is_some() && self.note == self.ending
    }

    /// What the key pressed next after an ask does, where `asked`
    /// says the ask still stood: Return closes, held on it doing no
    /// more, and Escape keeps. None for any other key, and for every
    /// key with nothing asked, which the list then takes as its own.
    pub(super) fn answers_an_end(
        &mut self,
        asked: bool,
        key: &KeyEvent,
        now: Instant,
    ) -> Option<Vec<Does>> {
        if !asked {
            return None;
        }
        match key.code {
            KeyCode::Enter => {
                self.note = None;
                self.asked = Some((KeyCode::Enter, now, Pressed::Once));
                Some(vec![Does::Close])
            }
            KeyCode::Esc => {
                self.note = None;
                Some(Vec::new())
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use crossterm::event::{Event, KeyEventKind};

    use super::super::Step;
    use super::super::rows::tests::over_the_list;
    use super::super::tests::{letter, noted, pi};
    use super::*;
    use crate::pressed::{NONE, key, pressed};

    const ASKS: [&str; 4] = [
        "close Gate on a Room?",
        "its worktree and branch stay",
        "Return closes it",
        "Escape keeps it",
    ];

    /// The list's keys with the line asking whether to close a cell.
    fn asked() -> Modes {
        let mut modes = over_the_list();
        modes.asks_to_end(&ASKS);
        assert!(modes.asks_an_end(), "nothing is asked");
        assert_eq!(noted(&modes), ASKS, "the line doesn't ask it");
        modes
    }

    #[test]
    fn d_d_asks_to_end_the_chosen_row_or_a_count_of_rows_and_closes_nothing() {
        let mut modes = over_the_list();
        // The first d waits for the second, and nothing is said of it.
        assert_eq!(pressed(&mut modes, &[letter('d')]), []);
        assert_eq!(noted(&modes), [""; 0], "a d that waits was said");
        assert_eq!(pressed(&mut modes, &[letter('d')]), [Does::End(1)]);
        assert!(!modes.asks_an_end(), "the keys asked before the window");
        // A count before it is that many rows, from the chosen one.
        assert_eq!(pressed(&mut modes, &[letter('3'), letter('d')]), []);
        assert_eq!(noted(&modes), [""; 0], "3 d that waits was said");
        assert_eq!(pressed(&mut modes, &[letter('d')]), [Does::End(3)]);
        // A d whose pair never comes ends nothing: another key after
        // it is said not to be here, and Escape lets it go.
        assert_eq!(pressed(&mut modes, &[letter('d'), letter('j')]), []);
        assert_eq!(noted(&modes), ["d j not here", "i types", ":q closes"]);
        let let_go = [letter('d'), key(KeyCode::Esc, NONE), letter('d')];
        assert_eq!(pressed(&mut modes, &let_go), []);
        assert_eq!(noted(&modes), [""; 0], "the d after Escape was said");
        assert_eq!(
            pressed(&mut modes, &[letter('d')]),
            [Does::End(1)],
            "Escape kept the first d waiting"
        );
    }

    #[test]
    fn d_over_rows_selected_asks_to_end_them_and_ends_the_selection() {
        let mut modes = over_the_list();
        assert_eq!(pressed(&mut modes, &[letter('V')]), [Does::Pick]);
        let down = [Does::Choose(Step::By(1))];
        assert_eq!(pressed(&mut modes, &[letter('j')]), down);
        // One d takes them, with no second to wait for.
        assert_eq!(pressed(&mut modes, &[letter('d')]), [Does::End(1)]);
        assert!(!modes.selects_rows(), "the selection outlived its d");
    }

    #[test]
    fn return_alone_closes_what_the_line_asks_about_and_only_as_the_next_key() {
        let mut modes = asked();
        let enter = key(KeyCode::Enter, NONE);
        // The d that asked is let go, which is no key pressed.
        let Event::Key(mut let_go) = letter('d') else {
            panic!("a letter is a key");
        };
        let_go.kind = KeyEventKind::Release;
        assert_eq!(modes.take(&Event::Key(let_go), pi(), Instant::now()), []);
        assert!(modes.asks_an_end(), "a key let go answered the ask");
        assert_eq!(pressed(&mut modes, from_ref(&enter)), [Does::Close]);
        assert!(!modes.asks_an_end(), "the ask outlived its answer");
        assert_eq!(noted(&modes), [""; 0], "the line asks it still");
        // Escape keeps the cell, and Return after it is the list's.
        let mut modes = asked();
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert!(!modes.asks_an_end(), "Escape left it asked");
        assert_eq!(noted(&modes), [""; 0], "the line asks it still");
        assert_eq!(pressed(&mut modes, from_ref(&enter)), [Does::Open]);
        // Any other key keeps it too, and does what it always does.
        let mut modes = asked();
        let down = [Does::Choose(Step::By(1))];
        assert_eq!(pressed(&mut modes, &[letter('j')]), down);
        assert!(!modes.asks_an_end(), "a key that moved left it asked");
        assert_eq!(pressed(&mut modes, from_ref(&enter)), [Does::Open]);
    }

    #[test]
    fn escape_at_an_ask_keeps_the_rows_selected_before_it() {
        let mut modes = over_the_list();
        assert_eq!(pressed(&mut modes, &[letter('V')]), [Does::Pick]);
        modes.asks_to_end(&ASKS);
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert!(modes.selects_rows(), "Escape answered and ended more");
    }

    #[test]
    fn an_ask_stands_only_while_the_list_has_the_keys_and_the_line_says_it() {
        // Words that take the line's place take the ask with them.
        let mut modes = asked();
        modes.note = Some(vec!["can't open Gate on a Room".to_owned()]);
        assert!(!modes.asks_an_end(), "asked under other words");
        let enter = key(KeyCode::Enter, NONE);
        assert_eq!(pressed(&mut modes, from_ref(&enter)), [Does::Open]);
        // So does the finder put away, and one asked of no list.
        let mut modes = asked();
        modes.stand(&["can't open Gate on a Room"]);
        assert!(!modes.asks_an_end(), "asked with no list");
        modes.asks_to_end(&ASKS);
        assert!(!modes.asks_an_end(), "asked where Return isn't its answer");
        assert_eq!(noted(&modes), ["can't open Gate on a Room"]);
    }

    #[test]
    fn u_has_the_window_bring_back_what_was_last_closed_and_answers_no_ask() {
        let mut modes = over_the_list();
        assert_eq!(pressed(&mut modes, &[letter('u')]), [Does::Undo(1)]);
        // A count before it says how many closes are taken back, as
        // one before his editor's says how many changes, and is
        // spent by it.
        assert_eq!(
            pressed(&mut modes, &[letter('3'), letter('u')]),
            [Does::Undo(3)]
        );
        assert_eq!(pressed(&mut modes, &[letter('u')]), [Does::Undo(1)]);
        // Over an ask it keeps the cells asked about, as any key but
        // Return does, and then does its own work.
        modes.asks_to_end(&ASKS);
        assert_eq!(pressed(&mut modes, &[letter('u')]), [Does::Undo(1)]);
        assert!(!modes.asks_an_end(), "u left the ask standing");
        // While rows are selected it leaves them selected.
        pressed(&mut modes, &[letter('V')]);
        assert_eq!(pressed(&mut modes, &[letter('u')]), [Does::Undo(1)]);
        assert_eq!(pressed(&mut modes, &[letter('d')]), [Does::End(1)]);
    }

    #[test]
    fn a_dot_has_the_window_ask_again_as_the_last_close_asked_and_is_no_key_over_a_selection() {
        let mut modes = over_the_list();
        assert_eq!(pressed(&mut modes, &[letter('.')]), [Does::Again(None)]);
        // A count before it takes the place of the rows the last
        // close took, as one before his editor's does, and is spent.
        let counted = [letter('4'), letter('.')];
        assert_eq!(pressed(&mut modes, &counted), [Does::Again(Some(4))]);
        assert_eq!(pressed(&mut modes, &[letter('.')]), [Does::Again(None)]);
        // Over an ask it keeps the cells asked about, and asks its own.
        modes.asks_to_end(&ASKS);
        assert_eq!(pressed(&mut modes, &[letter('.')]), [Does::Again(None)]);
        assert!(!modes.asks_an_end(), "a dot left the ask standing");
        // Over rows selected it is no key, and they stay selected.
        pressed(&mut modes, &[letter('V')]);
        assert_eq!(pressed(&mut modes, &[letter('.')]), []);
        assert_eq!(noted(&modes), [". not here", "i types", ":q closes"]);
        assert!(modes.selects_rows(), "a dot ended the selection");
    }
}
