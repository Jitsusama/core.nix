//! The command that says his words to the session he reads carries
//! them whole to the window, and says nothing where he typed none.

use crossterm::event::KeyCode;

use super::super::tests::{letter, normal};
use super::super::{Does, Mode};
use super::tests::ran;
use crate::pressed::{NONE, key, pressed};

#[test]
fn say_carries_his_words_to_the_window_and_leaves_the_keys_in_normal() {
    for line in ["Say", "Sa"] {
        let mut modes = normal();
        let said = [Does::Say("mend the tide's flake".to_owned())];
        let typed = format!("{line}  mend the tide's flake ");
        assert_eq!(ran(&mut modes, &typed), said, ":{line} and his words");
        assert_eq!(modes.mode, Mode::Normal, ":{line} floated a list");
        assert_eq!(modes.note, None, "what :{line} says");
        // Over a list it takes that list away: the words are for the
        // session shown under it.
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(ran(&mut modes, &typed), said, ":{line} over a list");
        assert_eq!(modes.mode, Mode::Normal, ":{line} left the list");
    }
}

#[test]
fn say_with_no_words_or_a_bang_says_so_in_vim_s_words_and_says_nothing() {
    for (line, says) in [
        ("Say", "E471: Argument required"),
        ("Say   ", "E471: Argument required"),
        ("Say!", "E477: No ! allowed"),
        ("Say! mend it", "E477: No ! allowed"),
    ] {
        let mut modes = normal();
        assert_eq!(ran(&mut modes, line), [], ":{line} said something");
        assert_eq!(modes.note, Some(vec![says.to_owned()]), ":{line}");
    }
}
