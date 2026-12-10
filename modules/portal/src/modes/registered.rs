//! A register named before a copy, as Vim names one: `"` and the
//! register's name, then the key that copies. The portal has one
//! place a copy goes, the clipboard, which is Vim's `+` and `*` and,
//! as his editor is set, the unnamed `"` too; so each of those three
//! names the copy that would be made without it, and `"+y` over a
//! selection or `"+yy` from Normal copy what `y` and `yy` copy. Any
//! other register isn't here, and is said not to be, since nothing
//! here could put back what it was given. After a register's name
//! only a copy's key is taken, `y` or `Y`, a count before it: a key
//! that moves the cursor there would move it in Vim and forget the
//! register, which nobody means, so it's spent with the keys waiting
//! and said not to be here. A count typed before the `"` and one
//! after the name are multiplied, as Vim multiplies them, and the
//! keys waiting are said where a count is, as its `showcmd` says
//! them. Without this the `"` was no key, and the `+` after it took
//! the cursor a line down before the copy.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Modes, named};
use crate::keys;

/// The registers that are the clipboard here.
const CLIPBOARD: &str = "+*\"";

impl Modes {
    /// What a key does to a register being named: `"` waits for the
    /// name, the name for a copy's key, and that key copies as it
    /// does with no register named. None where no `"` waits and the
    /// key is none, or the key is the chord to the next cell that
    /// needs him, which goes there from keys half pressed too.
    pub(super) fn registered(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Vec<Does>> {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let waits = first == Some('"') && !keys::asks_next(key);
        // A name is read only while its mark waits.
        let name = self.register.take().filter(|_| waits);
        let said = |count: Option<u32>| count.map_or_else(String::new, |count| count.to_string());
        match (name, key.code) {
            (None, KeyCode::Char('"')) if first.is_none() && plain => {
                self.yank = (count, None);
                self.note = Some(vec![format!("{}\"", said(count))]);
            }
            _ if !waits => return None,
            // Escape lets the keys waiting go, and says nothing.
            (_, KeyCode::Esc) => return Some(vec![]),
            (None, KeyCode::Char(name)) if plain && CLIPBOARD.contains(name) => {
                self.register = Some(name);
                self.note = Some(vec![format!("{}\"{name}", said(self.yank.0))]);
            }
            (Some(name), KeyCode::Char(figure @ '0'..='9'))
                if plain && (figure != '0' || count.is_some()) =>
            {
                self.counts_on(figure, count);
                self.register = Some(name);
                let before = said(self.yank.0);
                self.note = Some(vec![format!("{before}\"{name}{}", said(self.count))]);
            }
            (Some(_), KeyCode::Char('y' | 'Y')) if plain => {
                // Both counts are the copy's, multiplied.
                let before = self.yank.0;
                let both = before.unwrap_or(1).saturating_mul(count.unwrap_or(1));
                let times = before.or(count).map(|_| both);
                return Some(match self.selects {
                    Some(span) => self.selecting(key, now, span),
                    None => self.yanking(None, key, times, now).unwrap_or_default(),
                });
            }
            (name, code) => {
                let control = key.modifiers == KeyModifiers::CONTROL;
                let waiting = name.map_or_else(|| "\"".to_owned(), |name| format!("\" {name}"));
                let pressed = named(code, control, plain);
                self.note = Some(self.not_here(&format!("{waiting} {pressed}")));
                return Some(vec![]);
            }
        }
        self.pair = Some(('"', now));
        Some(vec![])
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted};
    use super::super::{Mode, Motion, Span, Taken};
    use super::*;
    use crate::pressed::{ALT, NONE, key, pressed};

    /// The keys that type each letter of some.
    fn typed(letters: &str) -> Vec<Event> {
        letters.chars().map(letter).collect()
    }

    const TO_THE_END: Taken = Taken::By(Motion::LineEnd);

    #[test]
    fn a_register_that_is_the_clipboard_names_the_copy_made_without_it() {
        for name in CLIPBOARD.chars() {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &typed("\"")), [], "the mark alone");
            // The keys waiting are said as his editor says them.
            assert_eq!(noted(&modes), ["\""], "the mark waiting");
            assert_eq!(pressed(&mut modes, &[letter(name)]), [], "\"{name}");
            assert_eq!(noted(&modes), [format!("\"{name}")], "\"{name} waiting");
            assert_eq!(pressed(&mut modes, &typed("y")), [], "\"{name}y");
            assert_eq!(
                pressed(&mut modes, &typed("y")),
                [Does::Yanks(Taken::Lines, 1)],
                "\"{name}yy"
            );
            assert!(modes.flashes(), "what \"{name}yy copied isn't lit");
            // And an object's keys after the y, as with none named.
            let keys = typed(&format!("\"{name}Y"));
            assert_eq!(pressed(&mut modes, &keys), [Does::Yanks(TO_THE_END, 1)]);
            assert_eq!(modes.mode, Mode::Normal, "\"{name}Y left normal");
            // Nothing waits after it: the next key is its own.
            assert_eq!(
                pressed(&mut modes, &typed("j")),
                [Does::Go(Motion::Down, 1)],
                "j after \"{name}Y"
            );
        }
    }

    #[test]
    fn over_a_selection_a_register_s_copy_is_the_selection_s_own() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &typed("vj\"+")).len(), 2, "v and j");
        assert_eq!(modes.selects(), Some(Span::Letters), "the name ended it");
        assert_eq!(pressed(&mut modes, &typed("y")), [Does::Yank]);
        assert_eq!(modes.selects(), None, "the selection outlived its copy");
        assert!(modes.flashes(), "what was copied isn't lit");
        // His editor's Y copies the lines it selects, whole.
        pressed(&mut modes, &typed("v"));
        assert_eq!(
            pressed(&mut modes, &typed("\"*Y")),
            [Does::Select(Span::Lines), Does::Yank]
        );
        // A key that copies nothing is spent, and it stands.
        pressed(&mut modes, &typed("V"));
        assert_eq!(
            pressed(&mut modes, &typed("\"+j")),
            [],
            "\"+j while selecting"
        );
        assert_eq!(noted(&modes), ["\" + j not here", "y yanks", "Esc ends"]);
        assert_eq!(modes.selects(), Some(Span::Lines), "a spent key ended it");
    }

    #[test]
    fn a_count_before_a_register_and_one_after_it_are_multiplied_and_said() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &typed("2\"")), []);
        assert_eq!(noted(&modes), ["2\""], "a count before the mark");
        assert_eq!(pressed(&mut modes, &typed("+")), []);
        assert_eq!(noted(&modes), ["2\"+"], "and the name after it");
        assert_eq!(pressed(&mut modes, &typed("3")), []);
        assert_eq!(noted(&modes), ["2\"+3"], "a count after the name");
        assert_eq!(pressed(&mut modes, &typed("0")), []);
        assert_eq!(noted(&modes), ["2\"+30"], "figure by figure, a 0 too");
        assert_eq!(
            pressed(&mut modes, &typed("yy")),
            [Does::Yanks(Taken::Lines, 60)]
        );
        // Either alone counts as one before a y does.
        assert_eq!(
            pressed(&mut modes, &typed("3\"*Y")),
            [Does::Yanks(TO_THE_END, 3)]
        );
        assert_eq!(
            pressed(&mut modes, &typed("\"\"4yy")),
            [Does::Yanks(Taken::Lines, 4)]
        );
        // And the counts are spent with it: the next has none.
        assert_eq!(
            pressed(&mut modes, &typed("\"+yy")),
            [Does::Yanks(Taken::Lines, 1)]
        );
        // A 0 with no count typed after the name is no figure.
        assert_eq!(pressed(&mut modes, &typed("2\"+0")), []);
        assert_eq!(noted(&modes), ["\" + 0 not here", "i types", ":q closes"]);
        assert_eq!(
            pressed(&mut modes, &typed("yy")),
            [Does::Yanks(Taken::Lines, 1)],
            "a count outlived the keys it was spent with"
        );
    }

    #[test]
    fn a_register_that_isn_t_the_clipboard_and_a_key_that_copies_nothing_are_spent() {
        let mut modes = normal();
        assert_eq!(
            pressed(&mut modes, &typed("\"a")),
            [],
            "a register of his own"
        );
        assert_eq!(noted(&modes), ["\" a not here", "i types", ":q closes"]);
        // The mark is spent with it: the y after is the first of two.
        assert_eq!(pressed(&mut modes, &typed("y")), [], "y after it");
        assert_eq!(noted(&modes), ["y"], "y waiting");
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        // After a name, a key that would move the cursor moves none.
        assert_eq!(pressed(&mut modes, &typed("\"+j")), [], "\"+j");
        assert_eq!(noted(&modes), ["\" + j not here", "i types", ":q closes"]);
        assert_eq!(
            pressed(&mut modes, &typed("j")),
            [Does::Go(Motion::Down, 1)],
            "j after the keys spent"
        );
        // Escape lets the keys waiting go and says nothing, after
        // the mark and after the name.
        for waiting in ["\"", "\"+"] {
            pressed(&mut modes, &typed(waiting));
            assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
            assert_eq!(noted(&modes), [""; 0], "Escape after {waiting} said so");
            assert_eq!(
                pressed(&mut modes, &typed("Y")),
                [Does::Yanks(TO_THE_END, 1)],
                "Y after {waiting} and Escape"
            );
        }
        // A name typed with Ctrl held is no name.
        let held = key(KeyCode::Char('+'), KeyModifiers::CONTROL);
        pressed(&mut modes, &typed("\""));
        assert_eq!(pressed(&mut modes, &[held]), [], "a name with Ctrl held");
        assert_eq!(
            noted(&modes),
            ["\" Ctrl++ not here", "i types", ":q closes"]
        );
        // And a mark is no key after another's first.
        assert_eq!(pressed(&mut modes, &typed("g\"")), [], "g and the mark");
        assert_eq!(noted(&modes), ["g \" not here", "i types", ":q closes"]);
    }

    #[test]
    fn the_chord_to_the_next_cell_goes_there_from_a_register_half_named() {
        for waiting in ["\"", "\"+"] {
            let mut modes = normal();
            pressed(&mut modes, &typed(waiting));
            let next = key(KeyCode::Char('n'), ALT);
            assert_eq!(pressed(&mut modes, &[next]), [Does::Next], "{waiting}");
            assert_eq!(noted(&modes), [""; 0], "it was said not to be here");
            // And the name is forgotten: a mark after it is a first.
            modes.register = Some('+');
            assert_eq!(
                pressed(&mut modes, &typed("\"")),
                [],
                "a mark after {waiting}"
            );
            assert_eq!(noted(&modes), ["\""], "a mark after {waiting} waiting");
        }
    }
}
