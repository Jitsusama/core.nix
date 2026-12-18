//! The commands that float a list hand the keys to it, but the one
//! whose list floats only once the node has said what it holds; and
//! a list the window took away is no longer there to close.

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

#[test]
fn answer_asks_for_what_the_cell_asks_and_leaves_the_keys_in_normal() {
    for line in ["Answer", "An", "Ans"] {
        let mut modes = normal();
        let asks = [Does::Answers(String::new())];
        assert_eq!(ran(&mut modes, line), asks, ":{line}");
        assert_eq!(modes.mode, Mode::Normal, ":{line} floated a list");
        assert_eq!(modes.note, None, "what :{line} says");
        // Over a list it takes that list away: its own floats over
        // the cell shown.
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(ran(&mut modes, line), asks, ":{line} over a list");
        assert_eq!(modes.mode, Mode::Normal, ":{line} left the list");
    }
    // What follows it is his own words to what the cell asks, as
    // he typed them but for the space round them.
    let mut modes = normal();
    let words = [Does::Answers("wait for the tide".to_owned())];
    let did = ran(&mut modes, "Answer  wait for the tide ");
    assert_eq!(did, words, "what followed it wasn't carried");
    assert_eq!(modes.mode, Mode::Normal, "his words floated a list");
    assert_eq!(modes.note, None, "what his words say");
    // It takes no `!`, in Vim's own words.
    let mut modes = normal();
    assert_eq!(ran(&mut modes, "Answer!"), [], ":Answer! asked");
    let says = "E477: No ! allowed".to_owned();
    assert_eq!(modes.note, Some(vec![says]), ":Answer!");
}

#[test]
fn a_command_line_the_window_stood_down_over_the_list_forgets_the_list() {
    // A window shrunk too small to float a finder stands him on
    // the cell, whatever line was open over the list: the finder
    // is gone, so the next :q is the window's.
    let mut modes = normal();
    pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
    pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter(':')]);
    assert_eq!(modes.under(), Some("g"), "the list left with the line");
    modes.stand(&["no room to find"]);
    let quit = [letter(':'), letter('q'), key(KeyCode::Enter, NONE)];
    assert_eq!(pressed(&mut modes, &quit[..1]), [], "the line didn't open");
    assert_eq!(
        modes.note, None,
        "what was said outlived the line's opening"
    );
    assert_eq!(
        pressed(&mut modes, &quit[1..]),
        [Does::Leave],
        ":q closed a finder that had gone"
    );
}
