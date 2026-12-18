//! The keys that go from one buffer to another, and the nine that
//! pick an answer to what the cell shown asks.
//!
//! A cell that asks him to pick names each answer on the row under
//! the line with its key as he comes to it (window/finding/picks.rs),
//! and that key gives the answer from where he stands: he typed his
//! yes into such a cell twice on 18 December 2026, and neither was
//! taken as the pick it was. The keys are Alt and a figure, 1 to 9.
//! A figure alone is a count, as his editor's is, Return and every
//! letter are Vim's or the leader's, and Alt held with a figure is
//! a key of nothing here, of his editor's or of his desktop's. What
//! a key picks, and whether anything was named to pick from, is the
//! window's to say: the modes know of no cell.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Counted, Does, Mode, Modes, Pressed};

/// Which answer Alt and `figure` pick, counted from none: the
/// first at 1 and the ninth at 9, and none at any other key.
fn picks(figure: char) -> Option<usize> {
    let nth = figure.to_digit(10)?.checked_sub(1)?;
    usize::try_from(nth).ok()
}

impl Modes {
    /// What a key that goes from one buffer to another does, where
    /// it's one: his own keys for `:bn` and `:bp`, his editor's for
    /// `:bfirst` and `:blast` beside them, and Vim's own key
    /// for the buffer he was in before, which with a count is the
    /// buffer of that number. A terminal says that key as Ctrl+^ or
    /// as Ctrl+6, with Shift held or not, as Vim takes either. Each
    /// is held as the leader's letters are: held, it would say it
    /// isn't here over the cell opened. A key that picks an answer
    /// is held as nothing: the window lets a question go as it is
    /// answered, so the key held on finds none to pick from.
    pub(super) fn between(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Does> {
        // Over a cell alone: a list's rows are not what it asks.
        if let (None, KeyCode::Char(figure), KeyModifiers::ALT) = (first, key.code, key.modifiers)
            && let Some(nth) = picks(figure)
            && self.mode == Mode::Normal
        {
            return Some(Does::Picks(nth));
        }
        let held = key.modifiers.difference(KeyModifiers::SHIFT);
        let does = match (first, key.code) {
            (Some(way @ (']' | '[')), KeyCode::Char('b')) if held.is_empty() => Does::Along {
                back: way == '[',
                times: count.unwrap_or(1),
            },
            (Some(way @ (']' | '[')), KeyCode::Char('B')) if held.is_empty() => {
                Does::Edge { last: way == ']' }
            }
            (None, KeyCode::Char('^' | '6')) if held == KeyModifiers::CONTROL => {
                count.map_or(Does::Back, |count| Does::Numbered(count, Counted::Key))
            }
            _ => return None,
        };
        self.asked = Some((key.code, now, Pressed::Once));
        Some(does)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::normal;
    use super::*;
    use crate::pressed::{ALT, CONTROL, NONE, SHIFT, key, pressed};

    #[test]
    fn alt_and_a_figure_pick_that_answer_and_a_figure_alone_stays_a_count() {
        for (figure, nth) in [('1', 0), ('2', 1), ('9', 8)] {
            let mut modes = normal();
            let did = pressed(&mut modes, &[key(KeyCode::Char(figure), ALT)]);
            assert_eq!(did, [Does::Picks(nth)], "Alt+{figure}");
            assert_eq!(modes.note, None, "Alt+{figure} said something");
        }
        // No tenth answer has a key, and a figure held with nothing
        // or with anything else picks none.
        for held in [NONE, CONTROL, ALT | CONTROL, ALT | SHIFT] {
            for figure in ['0', '1', '5'] {
                let mut modes = normal();
                let did = pressed(&mut modes, &[key(KeyCode::Char(figure), held)]);
                let picked = did.iter().any(|does| matches!(does, Does::Picks(_)));
                let alone = held == ALT && figure != '0';
                assert_eq!(picked, alone, "{figure} held with {held:?}: {did:?}");
            }
        }
    }

    #[test]
    fn a_figure_typed_after_a_key_that_picked_is_a_count_still() {
        let mut modes = normal();
        let keys = [
            key(KeyCode::Char('1'), ALT),
            key(KeyCode::Char('2'), NONE),
            key(KeyCode::Char('j'), NONE),
        ];
        let did = pressed(&mut modes, &keys);
        let after = did.get(1..).unwrap_or_default();
        assert_eq!(did.first(), Some(&Does::Picks(0)), "the pick: {did:?}");
        let twice = normal_after(&[key(KeyCode::Char('2'), NONE), key(KeyCode::Char('j'), NONE)]);
        assert_eq!(after, twice, "the count after a pick");
    }

    /// What `keys` do in Normal with nothing pressed before them.
    fn normal_after(keys: &[crossterm::event::Event]) -> Vec<Does> {
        pressed(&mut normal(), keys)
    }
}
