//! `y` from Normal on the cell's screen, as Vim's operator of that
//! key: it waits for what to copy, and copies it with no selection
//! made first. `yy` copies the cursor's line, and `i` or `a` and
//! the key that names an object copies that object, a word, what
//! brackets or quotes hold, or a paragraph (selecting.rs). A count
//! before the `y` and one after it are multiplied, as his editor
//! multiplies them, and the keys waiting are said where a count is,
//! as its `showcmd` says them. Any other key is spent with those
//! waiting and said not to be here, Escape aside. What was copied
//! is lit a moment, as his editor lights what it yanked.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Modes, Object, Of, named};
use crate::language;

/// What `y` takes from Normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// Whole lines from the cursor's on: `yy`.
    Lines,
    /// One of Vim's objects: `yiw`.
    Of(Object),
}

/// A `y` that waits: the count typed before it, and the `i` or `a`
/// typed after it once one was.
pub(super) type Waiting = (Option<u32>, Option<char>);

impl Modes {
    /// What a key does to a `y` pressed with nothing selected: the
    /// `y` itself waits, and each key after it is its own until it
    /// copies or is let go. None where no `y` waits and the key is
    /// no `y`. A selection's own `y` and the chord to the next cell
    /// that needs him are taken before a key comes here.
    pub(super) fn yanking(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Vec<Does>> {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let (before, way) = match (first, key.code) {
            (None, KeyCode::Char('y')) if plain => {
                self.waits_to_yank((count, None), None, now);
                return Some(vec![]);
            }
            (Some('y'), _) => self.yank,
            _ => return None,
        };
        let times = before.unwrap_or(1).saturating_mul(count.unwrap_or(1));
        let taken = match (way, key.code) {
            // Escape lets the keys waiting go, and says nothing.
            (_, KeyCode::Esc) => return Some(vec![]),
            (None, KeyCode::Char(figure @ '0'..='9'))
                if plain && (figure != '0' || count.is_some()) =>
            {
                self.counts_on(figure, count);
                self.waits_to_yank((before, None), self.count, now);
                return Some(vec![]);
            }
            (None, KeyCode::Char(way @ ('i' | 'a'))) if plain => {
                self.waits_to_yank((before, Some(way)), count, now);
                return Some(vec![]);
            }
            (None, KeyCode::Char('y')) if plain => Some(Taken::Lines),
            (Some(way), KeyCode::Char(names)) if plain => Of::named(names).map(|of| {
                let around = way == 'a';
                Taken::Of(Object { around, of })
            }),
            _ => None,
        };
        let Some(taken) = taken else {
            let control = key.modifiers == KeyModifiers::CONTROL;
            let waiting = way.map_or_else(|| "y".to_owned(), |way| format!("y {way}"));
            let pressed = named(key.code, control, plain);
            self.note = Some(self.not_here(&format!("{waiting} {pressed}")));
            return Some(vec![]);
        };
        self.flash = Some(now + language::yank_flash());
        Some(vec![Does::Yanks(taken, times)])
    }

    /// Has a `y` wait for its next key, said as his editor says the
    /// keys of a command half typed: the count before it, the `y`,
    /// the count after it and the `i` or `a`.
    fn waits_to_yank(&mut self, (before, way): Waiting, count: Option<u32>, now: Instant) {
        let said = |count: Option<u32>| count.map_or_else(String::new, |count| count.to_string());
        let after = way.map_or_else(String::new, String::from);
        self.note = Some(vec![format!("{}y{}{after}", said(before), said(count))]);
        self.yank = (before, way);
        self.count = count;
        self.pair = Some(('y', now));
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted};
    use super::super::{Mode, Span};
    use super::*;
    use crate::pressed::{ALT, NONE, key, pressed};
    use crate::words::Word;

    /// The keys that type each letter of a word.
    fn typed(word: &str) -> Vec<Event> {
        word.chars().map(letter).collect()
    }

    /// An object by its two keys.
    fn object(named: &str) -> Taken {
        let of = named.chars().nth(1).and_then(Of::named);
        Taken::Of(Object {
            around: named.starts_with('a'),
            of: of.expect("an object's key"),
        })
    }

    #[test]
    fn y_waits_for_what_to_copy_and_yy_copies_the_cursor_s_line() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter('y')]), [], "y alone");
        // The key waiting is said as his editor says one.
        assert_eq!(noted(&modes), ["y"], "y waiting");
        assert_eq!(
            pressed(&mut modes, &[letter('y')]),
            [Does::Yanks(Taken::Lines, 1)]
        );
        assert_eq!(noted(&modes), [""; 0], "yy still said");
        assert!(modes.flashes(), "what yy copied isn't lit");
        assert_eq!(modes.mode, Mode::Normal, "yy left normal");
        assert_eq!(modes.selects(), None, "yy began a selection");
        // Nothing waits after it: a y is the first of two again.
        assert_eq!(pressed(&mut modes, &[letter('y')]), [], "y after yy");
    }

    #[test]
    fn y_then_i_or_a_and_an_object_s_key_copies_that_object() {
        for named in ["iw", "aW", "i(", "ab", "i\"", "a`", "ip", "ap"] {
            let mut modes = normal();
            let keys = typed(&format!("y{named}"));
            assert_eq!(pressed(&mut modes, &keys[..2]), [], "y{named} half typed");
            let way = &named[..1];
            assert_eq!(noted(&modes), [format!("y{way}")], "y{way} waiting");
            assert_eq!(
                pressed(&mut modes, &keys[2..]),
                [Does::Yanks(object(named), 1)],
                "y{named}"
            );
            assert_eq!(noted(&modes), [""; 0], "y{named} still said");
            assert!(modes.flashes(), "what y{named} copied isn't lit");
            // The i gave the cell no keys, and nothing is selected.
            assert_eq!(modes.mode, Mode::Normal, "y{named} left normal");
            assert_eq!(modes.selects(), None, "y{named} began a selection");
        }
        let small = Of::Word(Word::Small);
        assert_eq!(
            object("iw"),
            Taken::Of(Object {
                around: false,
                of: small
            })
        );
    }

    #[test]
    fn a_count_before_y_and_one_after_it_are_multiplied_and_said_as_typed() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &typed("3y")), []);
        assert_eq!(noted(&modes), ["3y"], "a count before it");
        assert_eq!(
            pressed(&mut modes, &[letter('y')]),
            [Does::Yanks(Taken::Lines, 3)]
        );
        // One after it is said after it, figure by figure, a 0 too.
        assert_eq!(pressed(&mut modes, &typed("2y1")), []);
        assert_eq!(noted(&modes), ["2y1"], "a count after it");
        assert_eq!(pressed(&mut modes, &typed("0a")), []);
        assert_eq!(noted(&modes), ["2y10a"], "and the a after that");
        assert_eq!(
            pressed(&mut modes, &[letter('w')]),
            [Does::Yanks(object("aw"), 20)]
        );
        // After the y alone it counts as one before it does.
        assert_eq!(
            pressed(&mut modes, &typed("y4ip")),
            [Does::Yanks(object("ip"), 4)]
        );
        // The count is spent with it: the next y has none.
        assert_eq!(
            pressed(&mut modes, &typed("yy")),
            [Does::Yanks(Taken::Lines, 1)]
        );
        // A 0 with no count before it is no figure of one.
        assert_eq!(pressed(&mut modes, &typed("y0")), []);
        assert_eq!(noted(&modes)[0], "y 0 not here");
    }

    #[test]
    fn a_key_y_can_t_take_is_spent_with_it_and_escape_lets_it_go_unsaid() {
        for (keys, said) in [("yx", "y x not here"), ("yix", "y i x not here")] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &typed(keys)), [], "{keys}");
            assert_eq!(noted(&modes)[0], said, "{keys}");
            assert!(!modes.flashes(), "{keys} lit something");
            // It's spent: the same key again is its own.
            assert_eq!(
                pressed(&mut modes, &[letter('j')]).len(),
                1,
                "{keys} then j"
            );
        }
        // A count typed after the y goes with what's spent.
        let mut modes = normal();
        pressed(&mut modes, &typed("y3x"));
        assert_eq!(noted(&modes)[0], "y x not here");
        assert_eq!(
            pressed(&mut modes, &typed("yy")),
            [Does::Yanks(Taken::Lines, 1)]
        );
        for keys in ["y", "ya", "3y2"] {
            let mut modes = normal();
            pressed(&mut modes, &typed(keys));
            assert_eq!(
                pressed(&mut modes, &[key(KeyCode::Esc, NONE)]),
                [],
                "{keys}"
            );
            assert_eq!(noted(&modes), [""; 0], "Escape after {keys} said something");
            // Nothing waits after it, a count neither.
            assert_eq!(
                pressed(&mut modes, &typed("yy")),
                [Does::Yanks(Taken::Lines, 1)],
                "{keys}, Escape, yy"
            );
        }
    }

    #[test]
    fn over_a_selection_y_is_the_selection_s_own_and_an_object_s_key_copies_nothing() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        assert_eq!(pressed(&mut modes, &[letter('y')]), [Does::Yank]);
        // An i that waited over a selection the screen then lost
        // names no object to copy.
        let mut modes = normal();
        pressed(&mut modes, &typed("vi"));
        modes.unselected();
        assert_eq!(
            pressed(&mut modes, &[letter('w')]),
            [],
            "an object of nothing"
        );
        assert_eq!(modes.selects(), None::<Span>);
        // The chord to the next cell goes there from a y half typed,
        // and the y is let go.
        let mut modes = normal();
        pressed(&mut modes, &typed("yi"));
        let next = key(KeyCode::Char('n'), ALT);
        assert_eq!(pressed(&mut modes, &[next]), [Does::Next]);
    }
}
