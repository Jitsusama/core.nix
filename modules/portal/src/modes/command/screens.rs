//! The commands of what a session is shown as: `:Record`, which
//! shows all that was said in one in its cell's place, and `:Pi`,
//! which asks for a session that has no screen of pi's, and so is
//! shown as its record, to be given one. Each is a command of the
//! window's own, named by a capital as one of his own is in his
//! editor, and neither forces anything, so neither takes a `!`.

use super::super::{Does, Mode, Modes};

impl Modes {
    /// What `:Pi` does: the window is asked to have the session he
    /// reads given pi's screen, over a list too, which it takes
    /// away since it is for the session shown under it. Whether
    /// that session has one already is the window's to say.
    pub(super) fn screens(&mut self) -> Vec<Does> {
        self.mode = Mode::Normal;
        vec![Does::Screen]
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{listing, ran};
    use crate::modes::tests::{normal, noted};
    use crate::modes::{Does, Mode};

    #[test]
    fn record_asks_for_the_record_of_the_session_shown_or_of_a_buffer_by_its_number() {
        for line in ["Rec", "Reco", "Record"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [Does::Record(None)], ":{line}");
            assert_eq!(modes.mode, Mode::Normal, ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Over the finder's list it takes the finder away: the
        // record is of the cell shown under it.
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "Rec"), [Does::Record(None)]);
        assert_eq!(modes.mode, Mode::Normal);
        // A number after it is a buffer's, as `:b` takes one, and
        // the record is of that buffer's session.
        for (line, number) in [("Record 3", 3), ("Rec 12", 12), ("Record  0", 0)] {
            let mut modes = listing();
            assert_eq!(ran(&mut modes, line), [Does::Record(Some(number))]);
            assert_eq!(modes.mode, Mode::Normal, ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Nothing is forced by it, so it takes no `!`, with words
        // after it or none.
        for line in ["Record!", "Rec!", "Record! GATE01", "Record! 3"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            assert_eq!(noted(&modes), ["E477: No ! allowed"], "what :{line} says");
        }
        // A buffer is named by its number alone, so words after it
        // that are none are refused, as are words after a number.
        for after in ["GATE01", "3 4", "-3", "+3", "3rd", "99999999999"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, &format!("Record {after}")), []);
            let trailing = format!("E488: Trailing characters: {after}");
            assert_eq!(noted(&modes), [trailing.as_str()]);
        }
        // Short of its short form, or in small letters, it's none.
        for line in ["R", "Re", "rec", "record", "Records"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
    }

    #[test]
    fn pi_asks_for_pi_s_screen_for_the_session_he_reads_and_leaves_the_keys_in_normal() {
        let mut modes = normal();
        assert_eq!(ran(&mut modes, "Pi"), [Does::Screen], "what :Pi does");
        assert_eq!(modes.mode, Mode::Normal, "whose the keys are after :Pi");
        assert_eq!(modes.note, None, "what :Pi says");
        // Over the finder's list it takes the finder away: it is
        // for the session shown under it.
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "Pi"), [Does::Screen], ":Pi over a list");
        assert_eq!(modes.mode, Mode::Normal, ":Pi left the list");
    }

    #[test]
    fn pi_takes_no_bang_no_words_and_no_count_and_is_named_by_its_capital_alone() {
        // It forces nothing, so it takes no `!`.
        for line in ["Pi!", "Pi! GATE01"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            assert_eq!(noted(&modes), ["E477: No ! allowed"], "what :{line} says");
        }
        // It is for the session he reads, so it names none.
        for after in ["GATE01", "3", "now"] {
            let mut modes = normal();
            let line = format!("Pi {after}");
            assert_eq!(ran(&mut modes, &line), [], "what :{line} does");
            let trailing = format!("E488: Trailing characters: {after}");
            assert_eq!(noted(&modes), [trailing.as_str()], "what :{line} says");
        }
        let mut modes = normal();
        assert_eq!(ran(&mut modes, "2Pi"), [], "what :2Pi does");
        assert_eq!(noted(&modes), ["E481: No range allowed"], "what :2Pi says");
        // Short of its name, or in small letters, it's none.
        for line in ["P", "pi", "PI", "Pis"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
    }
}
