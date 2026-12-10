//! Selecting and copying rows of the finder's list, as his editor
//! selects and yanks whole lines of a buffer: `V` begins at the chosen
//! row, the keys that move the choice then moving the selection's end,
//! and `y` or Ctrl+C copies what's selected; `yy` copies the chosen row, or as
//! many as the count before it. A row has no letters to choose among,
//! so `v` is `V`, and either ends what either began, as Escape does.
//! `g v` selects again the rows last selected, which the window holds.
//! A selection is the list's: it's gone once the keys type again, go
//! in to a row or come up out of the list, and once the window takes
//! the keys from the list itself.

use std::time::Instant;

use super::{Does, Mode, Modes};
use crate::language;

impl Modes {
    /// Whether rows of the finder's list are being selected.
    pub fn selects_rows(&self) -> bool {
        self.rows && matches!(self.mode, Mode::Listed(_))
    }

    /// Selects no rows after all: the window found none selected
    /// before for `g v` to select again.
    pub fn selects_no_rows(&mut self) {
        self.rows = false;
    }

    /// Copies rows of the finder's list: those selected, which ends
    /// the selection, or the chosen one and as many after it as make
    /// the count. They stay lit for as long as his editor lights what
    /// it yanked.
    pub(super) fn copies(&mut self, now: Instant, count: Option<u32>) -> Vec<Does> {
        self.rows = false;
        self.flash = Some(now + language::yank_flash());
        vec![Does::Copy(count.unwrap_or(1))]
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::slice::from_ref;

    use crossterm::event::KeyCode;

    use super::super::Step;
    use super::super::tests::{letter, normal, noted, pi};
    use super::*;
    use crate::pressed::{CONTROL, NONE, key, pressed};

    /// The finder's list over nothing typed, its keys the list's.
    pub(in crate::modes) fn over_the_list() -> Modes {
        let mut modes = normal();
        let finds = [letter(' '), letter('f'), key(KeyCode::Esc, NONE)];
        pressed(&mut modes, &finds);
        assert_eq!(
            modes.mode,
            Mode::Listed(String::new()),
            "no list has the keys"
        );
        modes
    }

    #[test]
    fn y_y_copies_the_chosen_row_or_a_count_of_rows_which_stay_lit_a_moment() {
        let mut modes = over_the_list();
        // The first y waits for the second, and the line says so.
        assert_eq!(pressed(&mut modes, &[letter('y')]), []);
        assert_eq!(noted(&modes), ["y"]);
        let now = Instant::now();
        assert_eq!(modes.take(&letter('y'), pi(), now), [Does::Copy(1)]);
        assert!(modes.flashes(), "the row copied went dark at once");
        let until = now + language::yank_flash();
        assert_eq!(modes.wakes(), Some(until));
        modes.woke(until);
        assert!(!modes.flashes(), "it stayed lit past its moment");
        // A count before it is that many rows, from the chosen one.
        assert_eq!(pressed(&mut modes, &[letter('3'), letter('y')]), []);
        assert_eq!(noted(&modes), ["3y"]);
        assert_eq!(pressed(&mut modes, &[letter('y')]), [Does::Copy(3)]);
        // Any key puts the light out sooner, and does what it does.
        let down = [Does::Choose(Step::By(1))];
        assert_eq!(pressed(&mut modes, &[letter('j')]), down);
        assert!(!modes.flashes(), "a key left the rows lit");
        // A y whose pair never comes copies nothing: another key
        // after it is said not to be here, and Escape lets it go.
        assert_eq!(pressed(&mut modes, &[letter('y'), letter('j')]), []);
        assert_eq!(noted(&modes), ["y j not here", "i types", ":q closes"]);
        let let_go = [letter('y'), key(KeyCode::Esc, NONE), letter('y')];
        assert_eq!(pressed(&mut modes, &let_go), []);
        assert_eq!(noted(&modes), ["y"], "Escape kept the first y waiting");
        assert!(!modes.flashes(), "a y let go lit rows");
    }

    #[test]
    fn capital_y_copies_the_chosen_row_or_a_count_of_rows_and_the_rows_selected() {
        // With no second key to wait for: a row has no letters, so
        // to its end is the whole of it, and a count is that many.
        let mut modes = over_the_list();
        let now = Instant::now();
        assert_eq!(modes.take(&letter('Y'), pi(), now), [Does::Copy(1)]);
        assert_eq!(modes.note, None, "Y was left waiting");
        assert_eq!(modes.wakes(), Some(now + language::yank_flash()));
        let counted = [letter('3'), letter('Y')];
        assert_eq!(pressed(&mut modes, &counted), [Does::Copy(3)]);
        // The count is spent with it.
        assert_eq!(pressed(&mut modes, &[letter('Y')]), [Does::Copy(1)]);
        // Over rows selected it copies those, whatever was counted,
        // and ends the selection as y does.
        let selected = [letter('V'), letter('j'), letter('4'), letter('Y')];
        let copied = [Does::Pick, Does::Choose(Step::By(1)), Does::Copy(1)];
        assert_eq!(pressed(&mut modes, &selected), copied);
        assert!(!modes.selects_rows(), "the selection outlived its copy");
        // After a key that waits for a second it is no pair's, and
        // held with Control it is another key.
        for first in ['g', 'y', 'd'] {
            assert_eq!(pressed(&mut modes, &[letter(first), letter('Y')]), []);
            let not_here = format!("{first} Y not here");
            assert_eq!(noted(&modes)[0], not_here, "{first} Y");
        }
        let held = key(KeyCode::Char('Y'), CONTROL);
        assert_eq!(pressed(&mut modes, &[held]), [], "Ctrl+Y copied");
        assert!(!modes.flashes(), "a key that copied nothing lit rows");
    }

    #[test]
    fn capital_v_selects_rows_from_the_chosen_one_until_y_copies_them() {
        let copying = [letter('y'), key(KeyCode::Char('c'), CONTROL)];
        for (begins, copies) in ['V', 'v'].into_iter().zip(copying) {
            let mut modes = over_the_list();
            assert!(!modes.selects_rows(), "rows are selected unasked");
            assert_eq!(pressed(&mut modes, &[letter(begins)]), [Does::Pick]);
            assert!(modes.selects_rows(), "{begins} selected no rows");
            // The keys that move the choice move it still, a count
            // before them too, and the selection stands.
            let down = [Does::Choose(Step::By(2))];
            assert_eq!(pressed(&mut modes, &[letter('2'), letter('j')]), down);
            assert!(modes.selects_rows(), "moving the choice ended it");
            // One y copies it, with no second to wait for, and
            // Ctrl+C does as it does over any selection.
            let now = Instant::now();
            assert_eq!(modes.take(&copies, pi(), now), [Does::Copy(1)]);
            assert!(!modes.selects_rows(), "the selection outlived its copy");
            assert_eq!(modes.wakes(), Some(now + language::yank_flash()));
        }
    }

    #[test]
    fn ctrl_c_with_no_rows_selected_copies_nothing_and_isn_t_the_list_s_key() {
        let mut modes = over_the_list();
        let pressed = pressed(&mut modes, &[key(KeyCode::Char('c'), CONTROL)]);
        assert_eq!(pressed, [], "Ctrl+C copied with nothing selected");
        assert_eq!(noted(&modes), ["Ctrl+c not here", "i types", ":q closes"]);
        assert!(!modes.flashes(), "it lit rows");
    }

    #[test]
    fn a_selection_of_rows_ends_by_its_own_keys_and_once_the_keys_leave_the_list() {
        // Either key ends what either began, and Escape does, and
        // none of them asks anything or leaves the list.
        for ends in [letter('V'), letter('v'), key(KeyCode::Esc, NONE)] {
            let mut modes = over_the_list();
            pressed(&mut modes, &[letter('V')]);
            assert_eq!(pressed(&mut modes, from_ref(&ends)), [], "{ends:?}");
            assert!(!modes.selects_rows(), "{ends:?} left rows selected");
            assert_eq!(modes.mode, Mode::Listed(String::new()), "{ends:?}");
        }
        // An Escape that lets a waiting key go has done its work, and
        // the selection stands; one over a count ends both, as his
        // editor's does.
        let mut modes = over_the_list();
        pressed(&mut modes, &[letter('V'), letter('g')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert!(modes.selects_rows(), "Escape over a waiting g ended it");
        pressed(&mut modes, &[letter('3'), key(KeyCode::Esc, NONE)]);
        assert!(!modes.selects_rows(), "Escape over a count kept it");
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Choose(Step::By(1))]
        );
        // Going in to a row, coming up out of the list and every key
        // that types end it, so none stands when the list is back.
        let leaving = [key(KeyCode::Enter, NONE)]
            .into_iter()
            .chain("-iaIA/?:".chars().map(letter));
        for leaves in leaving {
            let mut modes = over_the_list();
            pressed(&mut modes, &[letter('V')]);
            pressed(&mut modes, from_ref(&leaves));
            assert!(!modes.rows, "{leaves:?} kept rows selected");
        }
        // Z Z closes the finder, and what opens next begins with none.
        let mut modes = over_the_list();
        pressed(&mut modes, &[letter('V'), letter('Z'), letter('Z')]);
        assert_eq!(modes.mode, Mode::Normal, "Z Z left the finder up");
        assert!(!modes.rows, "Z Z kept rows selected");
        // The window takes the keys from the list with no key of his
        // where the finder no longer fits, where it joins a cell and
        // where it hands the keys back, and none stands after those.
        for how in ["stood on the cell", "kept", "given back"] {
            let mut modes = over_the_list();
            pressed(&mut modes, &[letter('V')]);
            match how {
                "kept" => modes.keep(),
                "given back" => modes.give_back(None),
                _ => modes.stand(&["no room to find"]),
            }
            assert!(!modes.rows, "the keys {how} kept rows selected");
        }
        // And a list that lists something else has none selected.
        let mut modes = over_the_list();
        pressed(&mut modes, &[letter('V')]);
        modes.relisted("gate".to_owned());
        assert!(!modes.selects_rows(), "another list kept the selection");
    }

    #[test]
    fn g_v_has_the_window_select_the_last_rows_again_and_is_no_key_over_rows_selected() {
        let mut modes = over_the_list();
        // The g waits for its pair, and the v after it selects rows:
        // which ones is the window's to say.
        assert_eq!(pressed(&mut modes, &[letter('g')]), []);
        assert_eq!(pressed(&mut modes, &[letter('v')]), [Does::Repick]);
        assert!(modes.selects_rows(), "g v selected no rows");
        // Only the plain letter makes the pair.
        let mut held = over_the_list();
        let other = [letter('g'), key(KeyCode::Char('v'), CONTROL)];
        assert_eq!(pressed(&mut held, &other), []);
        assert_eq!(noted(&held), ["g Ctrl+v not here", "i types", ":q closes"]);
        assert!(!held.selects_rows(), "g and Ctrl+V selected rows");
        // Over rows selected the pair is no key, and they stay so.
        assert_eq!(pressed(&mut modes, &[letter('g'), letter('v')]), []);
        assert_eq!(noted(&modes), ["g v not here", "i types", ":q closes"]);
        assert!(modes.selects_rows(), "g v over rows selected ended them");
        // Where the window found none to select again, none are.
        modes.selects_no_rows();
        assert!(!modes.selects_rows(), "rows stayed selected with none to");
        assert_eq!(
            modes.mode,
            Mode::Listed(String::new()),
            "the list lost the keys"
        );
        // A count before the pair is spent and names nothing.
        let counted = [letter('3'), letter('g'), letter('v')];
        assert_eq!(pressed(&mut modes, &counted), [Does::Repick]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Choose(Step::By(1))],
            "a count before g v went on to the next key"
        );
    }
}
