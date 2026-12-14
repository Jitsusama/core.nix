//! The commands that float a list hand the keys to it.

use std::slice::from_ref;

use crossterm::event::KeyCode;

use super::super::tests::{letter, normal};
use super::super::{Does, Mode};
use super::tests::ran;
use crate::pressed::{NONE, key, pressed};

#[test]
fn ls_gives_the_keys_to_the_list_of_buffers_and_explore_to_the_list_of_every_cell() {
    for (line, floats) in [
        ("ls", Does::Buffers),
        ("Ex", Does::Browse),
        ("e .", Does::Browse),
        ("Looks", Does::Looks),
        ("Lo", Does::Looks),
        ("Look", Does::Looks),
    ] {
        let mut modes = normal();
        assert_eq!(ran(&mut modes, line), from_ref(&floats), ":{line}");
        assert_eq!(modes.mode, Mode::Listed(String::new()), ":{line}");
        assert_eq!(modes.note, None, "what :{line} says");
        // Over a list the one named takes its place, with nothing
        // typed over it: what he typed was typed over the other.
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(ran(&mut modes, line), [floats], ":{line} over a list");
        assert_eq!(modes.mode, Mode::Listed(String::new()), ":{line}");
    }
}
