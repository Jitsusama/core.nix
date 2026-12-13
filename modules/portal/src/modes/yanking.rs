//! `y` from Normal on the cell's screen, as Vim's operator of that
//! key: it waits for what to copy, and copies it with no selection
//! made first. `yy` copies the cursor's line, and `i` or `a` and
//! the key that names an object copies that object, a word, what
//! brackets or quotes hold, or a paragraph (selecting.rs). A key
//! that moves Normal's cursor copies what it would cross, as `yw`
//! and `y$` do, one to a letter of the line once its letter is
//! typed; and `Y` is `y$`, as his editor maps it. `yG` copies the
//! lines to the screen's last and `ygg` those to its first, `yge`
//! and `ygE` copy back to the end of the word before, and
//! after a count either copies those to the line it names, where
//! the cursor's own `G` goes after it; and after a count `y%`
//! copies those to the line that percent of the way down, where
//! the cursor's own `%` goes after one. A count before
//! the `y` and one after it are multiplied, as his editor
//! multiplies them, and nothing is said of the keys waiting, as it
//! says nothing of them with its `showcmd` off. Any other key is
//! spent with those waiting and said not to be here, Escape aside.
//! An arrow is the letter whose motion it is (modes.rs, `moving`).
//! Ctrl+Home after the `y` is `gg`, and Ctrl+End copies from the
//! cursor to the last letter of the last line, or of the line a
//! count names, that letter too: no letters of his editor's say
//! that one, which copies by letters where `yG` copies lines.
//! A `'` or a
//! backtick after the `y` waits for a mark's letter or the same
//! key again, and copies up to that place: by `'` the whole lines
//! from the cursor's to its line, by the backtick what stands
//! before the later of the two squares, and a count is spent as
//! his editor spends one to a mark (jumping.rs). What was copied
//! is lit a moment, as his editor lights what it yanked.
//!
//! An operator that would change what it works on, `d` or `c` or
//! one that shifts or lays out lines, waits by the same keys, and
//! once it has what to work on says that nothing here can be
//! changed and copies nothing (changing.rs).

use std::time::Instant;

use alacritty_terminal::index::Point;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Jump, Modes, Motion, Object, Of, Put, controlled, moving, named, not_here};
use crate::language;

/// What `y` takes from Normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// Whole lines from the cursor's on: `yy`.
    Lines,
    /// One of Vim's objects: `yiw`.
    Of(Object),
    /// What a motion crosses from the cursor: `yw`.
    By(Motion),
    /// Whole lines from the cursor's to the screen's last, or to
    /// its first when `back`: `yG` and `ygg`.
    End { back: bool },
    /// Whole lines from the cursor's to the one a count names,
    /// which is said as how many times over: `y3G` and `y3gg`.
    Line,
    /// What stands between the cursor and the last letter of the
    /// screen's last line, both taken, or when `counted` of the
    /// line a count names, which is said as how many times over:
    /// `y` before Ctrl+End, alone and after a count.
    Last { counted: bool },
    /// Whole lines from the cursor's to the one a count's percent
    /// of the way down the screen's lines names, the count said as
    /// how many times over: `y50%`.
    Percent,
    /// What stands between the cursor and a square of the screen
    /// the cell names, a place the cursor jumped from or one he
    /// marked: whole `lines` from one to the other, as `y'a`
    /// takes them, or else what's before the later of the two, as
    /// a backtick's does. No key says this one: the cell makes it
    /// of the place a `Does::YanksTo` names.
    To { to: Point, lines: bool },
}

impl Taken {
    /// Whether the key it's taken by is one Vim counts as a jump:
    /// to a line of the screen by `G`, `g g`, a percent or Ctrl+End,
    /// by paragraphs and to a bracket's other. Going there under `y`
    /// leaves the place the cursor stood, where it then rests
    /// elsewhere.
    pub fn jumps(self) -> bool {
        matches!(
            self,
            Self::End { .. }
                | Self::Line
                | Self::Last { .. }
                | Self::Percent
                | Self::By(Motion::ParagraphOn | Motion::ParagraphBack | Motion::Match)
        )
    }
}

/// A `y` that waits: the count typed before it, and the key typed
/// after it that waits for one more, once one was: `i` or `a` for
/// an object's, a key to a letter of the line for the letter, a
/// key to a mark for its letter, or `g` for its second.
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
            (None, KeyCode::Char(works)) if plain && self.operates(works) => {
                self.operator = works;
                self.waits_to_yank((count, None), None, now);
                return Some(vec![]);
            }
            // His editor's own map of it, to the line's end.
            (None, KeyCode::Char('Y')) if plain => {
                self.flash = Some(now + language::yank_flash());
                let to = Taken::By(Motion::LineEnd);
                return Some(vec![Does::Yanks(to, count.unwrap_or(1))]);
            }
            (Some('y'), _) => self.yank,
            _ => return None,
        };
        if let Some(mark @ ('\'' | '`')) = way
            && let Some(to) = Jump::after(mark, key.code).filter(|_| plain)
        {
            return Some(self.copied(Does::YanksTo(to), now));
        }
        let times = before.unwrap_or(1).saturating_mul(count.unwrap_or(1));
        // His editor's H, M and L name a row of the view after `y`
        // too, so many from its first or from its last: the lines
        // to it, which the cell knows and no key here does.
        if way.is_none()
            && let KeyCode::Char(row) = key.code
            && let Some(at) = Put::of(row).filter(|_| plain)
        {
            return Some(self.copied(Does::YanksOnto(at, times), now));
        }
        // After a count his editor's G and gg go to the line it
        // names, and so both copy to that line.
        let counted = before.or(count).is_some();
        let ends = |back| {
            if counted {
                Taken::Line
            } else {
                Taken::End { back }
            }
        };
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
            (None, KeyCode::Char(way @ ('i' | 'a' | 'f' | 'F' | 't' | 'T' | 'g' | '\'' | '`')))
                if plain =>
            {
                self.waits_to_yank((before, Some(way)), count, now);
                return Some(vec![]);
            }
            // An operator's own key again works on whole lines.
            (None, KeyCode::Char(again)) if plain && again == self.operator => Some(Taken::Lines),
            (None, KeyCode::Char('G')) if plain => Some(ends(false)),
            (Some('g'), KeyCode::Char('g')) if plain => Some(ends(true)),
            // His editor's Ctrl+Home is its `g g` after `y` too.
            (None, KeyCode::Home) if controlled(key) => Some(ends(true)),
            // And its Ctrl+End is to the last letter of the last
            // line, or of a count's, by letters.
            (None, KeyCode::End) if controlled(key) => Some(Taken::Last { counted }),
            (Some('g'), KeyCode::Char('e')) if plain => Some(Taken::By(Motion::WordEndBack)),
            (Some('g'), KeyCode::Char('E')) if plain => Some(Taken::By(Motion::BigWordEndBack)),
            (Some('g' | '\'' | '`'), _) => None,
            (None, KeyCode::Char(again @ (';' | ','))) if plain => {
                // With no letter gone to yet there's none to go to
                // again, and his editor says nothing of it.
                let Some(to) = self.letter_again(again) else {
                    return Some(vec![]);
                };
                Some(Taken::By(Motion::Letter(to)))
            }
            // After a count his editor's % goes to that percent of
            // the lines, and so it copies to that line.
            (None, KeyCode::Char('%')) if plain && counted => Some(Taken::Percent),
            // An arrow is its letter here too, as his editor's is.
            (None, _) if moving(key).is_some() => {
                moving(key).map(|moves| Taken::By(Motion::of(moves)))
            }
            (Some(way @ ('i' | 'a')), KeyCode::Char(names)) if plain => {
                Of::named(names).map(|of| {
                    let around = way == 'a';
                    Taken::Of(Object { around, of })
                })
            }
            (Some(way), KeyCode::Char(letter)) if plain => {
                Some(Taken::By(Motion::Letter(self.letter_after(way, letter))))
            }
            _ => None,
        };
        let Some(taken) = taken else {
            let works = self.operator;
            let waiting = way.map_or_else(|| works.to_string(), |way| format!("{works} {way}"));
            let pressed = named(key);
            self.note = Some(not_here(&format!("{waiting} {pressed}")));
            return Some(vec![]);
        };
        Some(self.copied(Does::Yanks(taken, times), now))
    }

    /// What an operator does once its keys are all in: `y` copies,
    /// and what it took is lit a moment; any other would change
    /// the screen, and says what his editor says of that.
    fn copied(&mut self, copies: Does, now: Instant) -> Vec<Does> {
        if self.operator != 'y' {
            self.changes_nothing();
            return vec![];
        }
        self.flash = Some(now + language::yank_flash());
        vec![copies]
    }

    /// Has a `y` wait for its next key, and says nothing of the keys
    /// of a command half typed, as his editor says nothing of them:
    /// the count before it, the `y`, the count after it and the key
    /// that waits for one more are kept and drawn nowhere.
    fn waits_to_yank(&mut self, (before, way): Waiting, count: Option<u32>, now: Instant) {
        self.yank = (before, way);
        self.count = count;
        self.pair = Some(('y', now));
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::Event;

    use super::super::tests::{GOES, letter, normal, noted};
    use super::super::{Letter, Mode, Span};
    use super::*;
    use crate::pressed::{ALT, CONTROL, NONE, key, pressed};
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
        // Nothing is said of the key waiting, as his editor says
        // nothing of one.
        assert_eq!(noted(&modes), [""; 0], "y was said while it waits");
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
            assert_eq!(noted(&modes), [""; 0], "y{way} was said while it waits");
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
    fn a_count_before_y_and_one_after_it_are_multiplied_and_none_is_said() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &typed("3y")), []);
        assert_eq!(noted(&modes), [""; 0], "a count before it was said");
        assert_eq!(
            pressed(&mut modes, &[letter('y')]),
            [Does::Yanks(Taken::Lines, 3)]
        );
        // One after it is kept figure by figure, a 0 too, and none
        // of it is said.
        assert_eq!(pressed(&mut modes, &typed("2y1")), []);
        assert_eq!(noted(&modes), [""; 0], "a count after it was said");
        assert_eq!(pressed(&mut modes, &typed("0a")), []);
        assert_eq!(noted(&modes), [""; 0], "and the a after that");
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
        // A 0 with no count typed after the y is no figure of one
        // but the key to the line's start, whatever went before.
        assert_eq!(
            pressed(&mut modes, &typed("2y0")),
            [Does::Yanks(Taken::By(Motion::LineStart), 2)]
        );
    }

    #[test]
    fn y_then_a_key_that_moves_the_cursor_copies_what_it_would_cross() {
        for (key, motion) in GOES {
            let mut modes = normal();
            assert_eq!(
                pressed(&mut modes, &typed(&format!("y{key}"))),
                [Does::Yanks(Taken::By(motion), 1)],
                "y{key}"
            );
            assert_eq!(noted(&modes), [""; 0], "y{key} still said");
            assert!(modes.flashes(), "what y{key} copied isn't lit");
            assert_eq!(modes.selects(), None, "y{key} began a selection");
        }
        // Counts go with one as with an object, before it or after.
        let mut modes = normal();
        assert_eq!(
            pressed(&mut modes, &typed("2y3w")),
            [Does::Yanks(Taken::By(Motion::WordOn), 6)]
        );
        // After a count his editor's % is no bracket's other end: it
        // copies to the line that percent of the way down.
        for (keys, percent) in [("y2%", 2), ("2y%", 2), ("2y30%", 60), ("y101%", 101)] {
            let mut modes = normal();
            let to = [Does::Yanks(Taken::Percent, percent)];
            assert_eq!(pressed(&mut modes, &typed(keys)), to, "{keys}");
            assert_eq!(noted(&modes), [""; 0], "{keys} still said");
        }
        assert_eq!(
            pressed(&mut modes, &typed("y%")),
            [Does::Yanks(Taken::By(Motion::Match), 1)],
            "with no count it's the bracket's other end"
        );
    }

    #[test]
    fn y_before_ctrl_end_copies_to_the_last_letter_and_the_key_map_lists_it() {
        let mut modes = normal();
        let ctrl_end = key(KeyCode::End, CONTROL);
        pressed(&mut modes, &typed("y"));
        let alone = Taken::Last { counted: false };
        let did = pressed(&mut modes, std::slice::from_ref(&ctrl_end));
        assert_eq!(did, [Does::Yanks(alone, 1)], "y and Ctrl+End");
        assert!(modes.flashes(), "what it copied isn't lit");
        assert_eq!(noted(&modes), [""; 0], "it said something");
        // A count before the y and one after it name the line.
        pressed(&mut modes, &typed("2y3"));
        let to_a_line = Taken::Last { counted: true };
        let did = pressed(&mut modes, &[ctrl_end]);
        assert_eq!(did, [Does::Yanks(to_a_line, 6)], "2y3 and Ctrl+End");
        let listed = crate::chords::every();
        let row = listed.iter().find(|row| row[0] == "y Ctrl+End");
        let does = row.map(|row| row[1].as_str());
        let said = "Copy from the cursor to the last line's last letter";
        assert_eq!(does, Some(said), "what the key map says of it");
    }

    #[test]
    fn y_before_h_m_or_l_copies_to_a_row_of_the_view_and_the_key_map_lists_each() {
        let listed = crate::chords::every();
        let rows = [
            (
                'H',
                Put::Top,
                "Copy the lines from the view's first row to the cursor's",
            ),
            (
                'M',
                Put::Middle,
                "Copy the lines between the cursor's and the view's middle row",
            ),
            (
                'L',
                Put::Bottom,
                "Copy the lines from the cursor's to the view's last row",
            ),
        ];
        for (row, at, said) in rows {
            let mut modes = normal();
            let did = pressed(&mut modes, &typed(&format!("y{row}")));
            assert_eq!(did, [Does::YanksOnto(at, 1)], "y {row}");
            assert!(modes.flashes(), "what y {row} copied isn't lit");
            assert_eq!(noted(&modes), [""; 0], "y {row} said something");
            // A count before the y and one after it name the row.
            let did = pressed(&mut modes, &typed(&format!("2y3{row}")));
            assert_eq!(did, [Does::YanksOnto(at, 6)], "2y3 {row}");
            let chord = format!("y {row}");
            let does = listed.iter().find(|listed| listed[0] == chord);
            let does = does.map(|listed| listed[1].as_str());
            assert_eq!(does, Some(said), "what the key map says of y {row}");
            // Under an operator that would change the screen it
            // copies nothing, and says what his editor says.
            let mut modes = normal();
            let did = pressed(&mut modes, &typed(&format!("d{row}")));
            assert_eq!(did, [], "d {row} did something");
            let said = "E21: Cannot make changes, 'modifiable' is off";
            assert_eq!(noted(&modes), [said], "what d {row} said");
            // And after a key that waits for one more it's no row.
            let mut modes = normal();
            let did = pressed(&mut modes, &typed(&format!("yg{row}")));
            assert_eq!(did, [], "y g {row} did something");
            let said = format!("y g {row} not here");
            assert_eq!(noted(&modes), [said.as_str()], "what y g {row} said");
            // Nor is it one with Ctrl held.
            let mut modes = normal();
            pressed(&mut modes, &typed("y"));
            let did = pressed(&mut modes, &[key(KeyCode::Char(row), CONTROL)]);
            assert_eq!(did, [], "y Ctrl+{row} did something");
            let said = format!("y Ctrl+{row} not here");
            assert_eq!(noted(&modes), [said.as_str()], "what y Ctrl+{row} said");
        }
    }

    #[test]
    fn capital_y_copies_to_the_line_s_end_as_his_editor_maps_it() {
        let mut modes = normal();
        let to_the_end = Taken::By(Motion::LineEnd);
        assert_eq!(
            pressed(&mut modes, &typed("Y")),
            [Does::Yanks(to_the_end, 1)]
        );
        assert!(modes.flashes(), "what Y copied isn't lit");
        assert_eq!(noted(&modes), [""; 0], "Y said something");
        // A count before it is that many lines' ends down, and spent.
        assert_eq!(
            pressed(&mut modes, &typed("3Y")),
            [Does::Yanks(to_the_end, 3)]
        );
        assert_eq!(
            pressed(&mut modes, &typed("Y")),
            [Does::Yanks(to_the_end, 1)]
        );
        // After a y it's no key of the y's.
        assert_eq!(pressed(&mut modes, &typed("yY")), []);
        assert_eq!(noted(&modes)[0], "y Y not here");
    }

    #[test]
    fn y_then_capital_g_or_gg_copies_the_lines_to_an_end_of_the_screen_s() {
        let mut modes = normal();
        let to = |back| [Does::Yanks(Taken::End { back }, 1)];
        assert_eq!(pressed(&mut modes, &typed("yG")), to(false));
        assert!(modes.flashes(), "what yG copied isn't lit");
        // The g waits for its second, and nothing is said of it.
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &typed("yg")), [], "y and one g");
        assert_eq!(noted(&modes), [""; 0], "y g was said while it waits");
        assert!(!modes.flashes(), "a g that waits lit something");
        assert_eq!(pressed(&mut modes, &typed("g")), to(true));
        assert_eq!(noted(&modes), [""; 0], "ygg still said");
        assert!(modes.flashes(), "what ygg copied isn't lit");
        // After the g his editor's e and E go back to a word's end,
        // and a count before the y and one after it are multiplied.
        let back = |motion, times| [Does::Yanks(Taken::By(motion), times)];
        assert_eq!(
            pressed(&mut modes, &typed("yge")),
            back(Motion::WordEndBack, 1)
        );
        assert!(modes.flashes(), "what yge copied isn't lit");
        let big = pressed(&mut modes, &typed("2y3gE"));
        assert_eq!(big, back(Motion::BigWordEndBack, 6));
        // Any other key after the g is spent with both, a capital
        // G too, and nothing then waits.
        for (keys, said) in [("ygx", "y g x not here"), ("ygG", "y g G not here")] {
            assert_eq!(pressed(&mut modes, &typed(keys)), [], "{keys}");
            assert_eq!(noted(&modes)[0], said, "{keys}");
            assert_eq!(pressed(&mut modes, &typed("yG")), to(false), "{keys}, yG");
        }
        // Held with Alt neither is a key of the y's.
        for (first, held) in [("y", 'G'), ("yg", 'g')] {
            let mut modes = normal();
            pressed(&mut modes, &typed(first));
            let held = key(KeyCode::Char(held), ALT);
            assert_eq!(pressed(&mut modes, &[held]), [], "after {first}");
            assert!(!modes.flashes(), "Alt after {first} lit something");
        }
    }

    #[test]
    fn y_then_a_counted_capital_g_or_gg_copies_the_lines_to_the_one_it_names() {
        // After a count each goes to the line it names in his
        // editor, a count before the y and one after it multiplied.
        let counted = [
            ("y2G", 2),
            ("2yG", 2),
            ("y1G", 1),
            ("y12gg", 12),
            ("3ygg", 3),
            ("2y3G", 6),
            ("3y2gg", 6),
        ];
        for (keys, line) in counted {
            let mut modes = normal();
            let to = [Does::Yanks(Taken::Line, line)];
            assert_eq!(pressed(&mut modes, &typed(keys)), to, "{keys}");
            assert_eq!(noted(&modes), [""; 0], "{keys} still said");
            assert!(modes.flashes(), "what {keys} copied isn't lit");
        }
        // Nothing is said of the keys waiting or of their counts.
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &typed("2y3g")), [], "2y3g");
        assert_eq!(noted(&modes), [""; 0], "2y3g was said while it waits");
        // A count that names no line, typed and then let go by a
        // key that isn't the y's, copies nothing.
        assert_eq!(pressed(&mut modes, &typed("x")), [], "2y3gx");
        assert_eq!(noted(&modes)[0], "y g x not here");
        assert_eq!(
            pressed(&mut modes, &typed("yG")),
            [Does::Yanks(Taken::End { back: false }, 1)],
            "a count spent stayed"
        );
    }

    #[test]
    fn y_then_a_key_to_a_letter_waits_for_the_letter_and_copies_to_it() {
        let yanks = |to, times| [Does::Yanks(Taken::By(Motion::Letter(to)), times)];
        for way in ['f', 'F', 't', 'T'] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &typed(&format!("2y3{way}"))), []);
            assert_eq!(noted(&modes), [""; 0], "2y3{way} was said while it waits");
            let again = Letter {
                letter: 'i',
                back: way.is_uppercase(),
                till: way.eq_ignore_ascii_case(&'t'),
                again: true,
            };
            let first = Letter {
                again: false,
                ..again
            };
            // The letter is any he can type, a key of the y's too.
            assert_eq!(pressed(&mut modes, &typed("i")), yanks(first, 6), "y{way}i");
            assert!(modes.flashes(), "what y{way}i copied isn't lit");
            // It's kept, for y to go to again either way and for ;.
            assert_eq!(pressed(&mut modes, &typed("y;")), yanks(again, 1), "y;");
            let other = Letter {
                back: !again.back,
                ..again
            };
            assert_eq!(pressed(&mut modes, &typed("3y,")), yanks(other, 3), "3y,");
            assert_eq!(
                pressed(&mut modes, &typed(";")),
                [Does::Go(Motion::Letter(again), 1)],
                "; after y{way}i"
            );
        }
    }

    #[test]
    fn y_to_a_letter_again_with_none_gone_to_yet_copies_nothing_and_says_nothing() {
        let mut modes = normal();
        for keys in ["y;", "y,"] {
            assert_eq!(pressed(&mut modes, &typed(keys)), [], "{keys}");
            assert_eq!(noted(&modes), [""; 0], "{keys} said something");
            assert!(!modes.flashes(), "{keys} lit something");
            // The y is spent with it.
            assert_eq!(
                pressed(&mut modes, &typed("j")),
                [Does::Go(Motion::Down, 1)],
                "{keys} then j"
            );
        }
        // Escape lets a y that waits for a letter go, and a key that
        // types no letter is spent with it.
        pressed(&mut modes, &typed("yf"));
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert_eq!(noted(&modes), [""; 0], "Escape after yf said something");
        pressed(&mut modes, &typed("yt"));
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Enter, NONE)]), []);
        assert_eq!(noted(&modes)[0], "y t Return not here");
        assert!(!modes.flashes(), "a letter untyped lit something");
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
