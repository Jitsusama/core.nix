//! The cell's side of the places its cursor jumped from (jumps.rs):
//! the keys that jump leave one here, Vim's keys through them go
//! back to where each now is on the screen, a mark of his own
//! names one by a letter, and `y` copies up to one.

use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, PoisonError};
use std::time::Instant;

use alacritty_terminal::term::Term;

use super::{Joined, Listener, NOWHERE, seat, settle, step};
use crate::jumps::{self, Jumps, Place};
use crate::modes::{Jump, Motion, Put, Taken};
use crate::select::Picked;
use crate::{select, view};

impl Joined {
    /// The places the cursor jumped from.
    fn jumps(&self) -> MutexGuard<'_, Jumps> {
        self.jumps.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the place a key that jumps took the cursor `from`, as
    /// Vim keeps it: asked once the key has gone where it goes, by
    /// the keys Vim counts as jumps, and only where Vim's would have
    /// gone somewhere, since one that found nothing leaves no place.
    pub(super) fn jumped(&self, screen: &Term<Listener>, from: Place) {
        let mut kept = self.jumps();
        kept.leaves(from);
        kept.lands(&jumps::place(screen));
    }

    /// Names the square the window's own cursor is on by a small
    /// letter, as Vim's `m` and the letter marks one, in place of
    /// any the letter named; with no letter it's kept as the place
    /// a jump was made from, as Vim's `m'` keeps it.
    pub fn mark(&self, letter: Option<char>) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        let place = jumps::place(&screen);
        let mut kept = self.jumps();
        match letter {
            Some(letter) => kept.names(letter, place),
            None => kept.marks(place),
        }
        drop(kept);
        self.left(&mut screen, owed);
    }

    /// Takes the window's own cursor through the places it jumped
    /// from, as Vim's Ctrl+O, Ctrl+I, `''` and two backticks take
    /// one: back through them or on, or to the place the last jump
    /// was made from or one he named by a letter, either of which
    /// is a jump itself. Each place is where
    /// its line now is on the screen (`jumps::square`), at its column
    /// or at its line's first letter for `''`; a closed fold it's in
    /// opens, as Vim's opens at a mark, the view goes after the
    /// cursor, and a selection's end with it. Where there's no such
    /// place the cursor stays and why is said.
    pub fn jump(&self, jump: Jump) -> Result<(), &'static str> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        self.moved.store(true, Ordering::Relaxed);
        let to = match self.place_of(jump, jumps::place(&screen)) {
            Ok(to) => to,
            Err(why) => {
                self.left(&mut screen, owed);
                return Err(why);
            }
        };
        // Back to where the last jump was made, or to a mark, is a
        // jump from here.
        let made = !matches!(jump, Jump::Walk { .. });
        self.wanted.store(NOWHERE, Ordering::Relaxed);
        let back = screen.grid().display_offset();
        let square = jumps::square(&screen, &to);
        screen.vi_mode_cursor.point.line = square.line;
        let breaks = self.breaks(&screen);
        settle(&mut screen, square.column.0, breaks);
        if jump.by_line() {
            step(&mut screen, Motion::LineFirst, 1, breaks);
        }
        if made {
            // On the square he stood on, the place `''` goes to is
            // the one it was, as Vim's is.
            self.jumps().lands(&jumps::place(&screen));
        }
        self.opens_over(&screen);
        let hidden = self.hidden(&screen);
        view::bring_from(&mut screen, &hidden, &self.bare, back);
        select::follow(&mut screen);
        self.left(&mut screen, owed);
        Ok(())
    }

    /// The place a key to one goes to `from` where the cursor is,
    /// or why there's none. Back to where the last jump was made,
    /// or to a mark, is a jump from here, which leaves `from`.
    fn place_of(&self, jump: Jump, from: Place) -> Result<Place, &'static str> {
        let mut kept = self.jumps();
        let to = match jump {
            Jump::Walk { back: true, times } => kept
                .walks(&from, true, times)
                .cloned()
                .ok_or("no older place jumped from"),
            Jump::Walk { back: false, times } => kept
                .walks(&from, false, times)
                .cloned()
                .ok_or("no newer place jumped from"),
            Jump::Before { .. } => kept.before().cloned().ok_or("no jump made here yet"),
            Jump::Named { letter, .. } => kept.named(letter).cloned().ok_or("E20: Mark not set"),
        };
        if to.is_ok() && !matches!(jump, Jump::Walk { .. }) {
            kept.leaves(from);
        }
        to
    }

    /// What `y` takes between the window's own cursor and the place
    /// the last jump was made from or one he named by a letter, as
    /// his clipboard takes it, with how much that is: `y'a` the
    /// whole lines from the cursor's to the place's, a backtick's
    /// what stands before the later of the two squares. The place
    /// is where its line now is on the screen. Going to one is a
    /// jump from where the cursor stood even under `y`, as Vim's
    /// is, and where the cursor rests once it has copied is the
    /// place that jump landed. Why, where there's no such place;
    /// nothing where the two are one square.
    pub fn operated_to(&self, jump: Jump) -> Result<Option<(String, Picked)>, &'static str> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        let to = match self.place_of(jump, jumps::place(&screen)) {
            Ok(to) => to,
            Err(why) => {
                self.left(&mut screen, owed);
                return Err(why);
            }
        };
        let taken = Taken::To {
            to: jumps::square(&screen, &to),
            lines: jump.by_line(),
        };
        let took = self.takes(&mut screen, (taken, 1), owed);
        self.jumps().lands(&jumps::place(&screen));
        Ok(took)
    }

    /// What `y` takes from the line of the window's own cursor to a
    /// row of the view, as his clipboard takes it, with how much
    /// that is: the whole lines from one to the other, as his
    /// editor's `y` before H, M or L takes them, to the row the
    /// key names with no margin kept from the view's edges
    /// (`view::line_onto`). A row before the cursor's is where the
    /// cursor then rests, and going there is a jump from where it
    /// stood, as Vim's is under `y` too.
    pub fn operated_onto(&self, at: Put, times: u32) -> Option<(String, Picked)> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        let (from, began) = (jumps::place(&screen), screen.vi_mode_cursor.point);
        let hidden = self.hidden(&screen);
        let line = view::line_onto(&screen, &hidden, &self.bare, at, times);
        let took = self.takes(&mut screen, (Taken::Line, line), owed);
        if screen.vi_mode_cursor.point != began {
            self.jumped(&screen, from);
        }
        took
    }

    /// What `y` takes from the window's own cursor, `times` over, as
    /// his clipboard takes it, with how much that is: whole lines,
    /// one of Vim's objects or what a motion crosses, as his
    /// editor's operator takes it.
    /// It's held as a selection is, for the window to leave lit a
    /// moment, and the cursor goes where his editor's does once it
    /// has copied. Nothing where the screen holds nothing of it.
    /// By a key Vim counts as a jump, going where the cursor then
    /// rests is a jump from where it stood, as his editor's `y g g`
    /// is; where the cursor stays, as after `y G`, the last jump
    /// stands (Neovim 0.12.6, asked of each key `Taken::jumps` names).
    pub fn operated(&self, taken: Taken, times: u32) -> Option<(String, Picked)> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        let (from, began) = (jumps::place(&screen), screen.vi_mode_cursor.point);
        let took = self.takes(&mut screen, (taken, times), owed);
        if taken.jumps() && screen.vi_mode_cursor.point != began {
            self.jumped(&screen, from);
        }
        took
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{
        CLOSED, GOES_ON, LAST, TALL, on_the_first_box, read, shown_in, stood, told_until,
    };
    use super::*;
    use crate::modes::{Fold, Move, Seek, Span};
    use crate::seek::Found;

    const LINE: Jump = Jump::Before { square: false };
    const SQUARE: Jump = Jump::Before { square: true };
    const BACK: Jump = Jump::Walk {
        back: true,
        times: 1,
    };
    const ON: Jump = Jump::Walk {
        back: false,
        times: 1,
    };
    const NONE_YET: Result<(), &str> = Err("no jump made here yet");
    const NONE_OLDER: Result<(), &str> = Err("no older place jumped from");
    const NONE_NEWER: Result<(), &str> = Err("no newer place jumped from");

    /// The column the window's own cursor is in, and what its row
    /// reads.
    fn here(joined: &Joined) -> (u16, String) {
        let ((column, _), reads) = stood(joined);
        (column, reads)
    }

    fn at(column: u16, reads: &str) -> (u16, String) {
        (column, reads.to_owned())
    }

    /// A cell that said sixty lines and `end`, joined with the keys
    /// the window's and its cursor three squares into `line 58`.
    fn on_line_58() -> Joined {
        let (joined, _, _) = shown_in(GOES_ON, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 3);
        joined.go(Motion::LineStart, 1);
        joined.go(Motion::Right, 3);
        assert_eq!(here(&joined), at(3, "line 58"));
        joined
    }

    #[test]
    fn the_mark_s_key_twice_goes_where_the_last_jump_was_made_from_and_back_again() {
        let joined = on_line_58();
        assert_eq!(joined.jump(LINE), NONE_YET);
        assert_eq!(joined.jump(SQUARE), NONE_YET);
        assert_eq!(here(&joined), at(3, "line 58"), "it went somewhere");
        joined.scroll(Move::Top);
        assert_eq!(here(&joined), at(3, "line 1"));
        // One that leaves him on the square he's on leaves the place
        // to go back to as it was, as Vim's does.
        joined.scroll(Move::Top);
        // By `''` it's the line's first letter.
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined), at(0, "line 58"));
        // Which is a jump itself: by backticks it's the square that
        // one was made from, and twice there and back.
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 1"));
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(0, "line 58"));
        // A key that's no jump leaves the place as it was.
        joined.go(Motion::Down, 2);
        joined.go(Motion::Right, 2);
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 1"));
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined), at(0, "line 60"));
        // The column a run of j and k kept is let go.
        joined.go(Motion::Right, 5);
        joined.go(Motion::Up, 1);
        joined.jump(SQUARE).expect("a place to go back to");
        joined.go(Motion::Down, 1);
        assert_eq!(here(&joined), at(3, "line 2"));
    }

    #[test]
    fn a_mark_of_his_own_names_a_square_and_is_gone_to_by_its_line_or_its_square() {
        let joined = on_line_58();
        let named = |letter, square| Jump::Named { letter, square };
        assert_eq!(joined.jump(named('a', false)), Err("E20: Mark not set"));
        assert_eq!(here(&joined), at(3, "line 58"), "it went somewhere");
        assert_eq!(joined.jump(LINE), NONE_YET, "it left a place");
        joined.mark(Some('a'));
        joined.go(Motion::Up, 20);
        joined.mark(Some('b'));
        assert_eq!(joined.jump(named('a', true)), Ok(()));
        assert_eq!(here(&joined), at(3, "line 58"));
        // Going to one is a jump: `''` goes back to where it was
        // made from, and by a quote it's the line's first letter.
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 38"));
        assert_eq!(joined.jump(named('a', false)), Ok(()));
        assert_eq!(here(&joined), at(0, "line 58"));
        assert_eq!(joined.jump(named('b', true)), Ok(()));
        assert_eq!(here(&joined), at(3, "line 38"));
        // A letter that names again names the new square alone.
        joined.go(Motion::Right, 2);
        joined.mark(Some('a'));
        joined.scroll(Move::Top);
        assert_eq!(joined.jump(named('a', true)), Ok(()));
        assert_eq!(here(&joined), at(5, "line 38"));
        // Marked with no letter, the square is the one a jump was
        // made from, wherever he then goes.
        joined.go(Motion::Down, 4);
        joined.mark(None);
        joined.go(Motion::Down, 3);
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(5, "line 42"));
        assert_eq!(joined.jump(BACK), Ok(()));
        assert_eq!(here(&joined), at(5, "line 45"));
    }

    #[test]
    fn y_to_a_row_of_the_view_copies_whole_lines_to_it_and_is_a_jump_from_where_he_stood() {
        let joined = on_line_58();
        let copied = |text: &str, lines| Some((text.to_owned(), Picked::Lines(lines)));
        // The screen shows from line 50 to `end` under line 60. To
        // its last row, with no margin kept from it, the cursor
        // stays, which leaves no place to go back to.
        let under = copied("line 58\nline 59\nline 60\nend\n", 4);
        assert_eq!(joined.operated_onto(Put::Bottom, 1), under, "y L");
        assert_eq!(here(&joined), at(3, "line 58"), "y L moved the cursor");
        assert_eq!(joined.jump(LINE), NONE_YET, "y L left a place");
        // To the second row from its last it's a line fewer.
        let fewer = copied("line 58\nline 59\nline 60\n", 3);
        assert_eq!(joined.operated_onto(Put::Bottom, 2), fewer, "y 2 L");
        // To its first row the cursor rests there, as far along the
        // line as it stood, and that was a jump.
        let over: Vec<String> = (50..=58).map(|line| format!("line {line}\n")).collect();
        assert_eq!(
            joined.operated_onto(Put::Top, 1),
            copied(&over.concat(), 9),
            "y H"
        );
        assert_eq!(here(&joined), at(3, "line 50"), "y H rests elsewhere");
        assert_eq!(joined.jump(SQUARE), Ok(()), "y H left no place");
        assert_eq!(here(&joined), at(3, "line 58"), "back from y H");
    }

    #[test]
    fn y_by_a_key_that_jumps_leaves_the_place_only_where_the_cursor_then_rests_elsewhere() {
        let paragraphs = Taken::By(Motion::ParagraphBack);
        // Each goes up the screen's lines, the cursor rests where
        // it took from, and that was a jump: `y g g`, `y 3 G`,
        // `y 10 %`, `y 3 Ctrl+End` and `y {`.
        for (taken, times, rests, key) in [
            (Taken::End { back: true }, 1, "line 1", "y g g"),
            (Taken::Line, 3, "line 3", "y 3 G"),
            (Taken::Percent, 10, "line 7", "y 10 %"),
            (Taken::Last { counted: true }, 3, "line 3", "y 3 Ctrl+End"),
            (paragraphs, 1, "line 1", "y {"),
        ] {
            let joined = on_line_58();
            let copied = joined.operated(taken, times);
            assert!(copied.is_some(), "{key} copied nothing");
            assert_eq!(here(&joined).1, rests, "where {key} rests");
            assert_eq!(joined.jump(SQUARE), Ok(()), "{key} left no place");
            assert_eq!(here(&joined), at(3, "line 58"), "back from {key}");
        }
        // Each of these goes down them, the cursor stays, and no
        // place is left: `y G`, `y 60 G`, `y 99 %`, `y Ctrl+End`
        // and `y }`.
        for (taken, times, key) in [
            (Taken::End { back: false }, 1, "y G"),
            (Taken::Line, 60, "y 60 G"),
            (Taken::Percent, 99, "y 99 %"),
            (Taken::Last { counted: false }, 1, "y Ctrl+End"),
            (Taken::By(Motion::ParagraphOn), 1, "y }"),
        ] {
            let joined = on_line_58();
            let copied = joined.operated(taken, times);
            assert!(copied.is_some(), "{key} copied nothing");
            assert_eq!(here(&joined), at(3, "line 58"), "{key} moved the cursor");
            assert_eq!(joined.jump(LINE), NONE_YET, "{key} left a place");
        }
        // A key that is no jump leaves none wherever the cursor
        // rests: `y k` and `y b`.
        for (motion, rests, key) in [
            (Motion::Up, at(3, "line 57"), "y k"),
            (Motion::WordBack, at(0, "line 58"), "y b"),
        ] {
            let joined = on_line_58();
            let copied = joined.operated(Taken::By(motion), 1);
            assert!(copied.is_some(), "{key} copied nothing");
            assert_eq!(here(&joined), rests, "where {key} rests");
            assert_eq!(joined.jump(LINE), NONE_YET, "{key} left a place");
        }
    }

    #[test]
    fn y_to_a_bracket_s_other_leaves_the_place_only_back_from_the_closing_one() {
        let reads = "see (a b) x";
        let on_square = |square| {
            let script = "stty -echo; echo 'see (a b) x'; printf end; sleep 30";
            let (joined, _, _) = shown_in(script, "end", TALL);
            joined.stand(true);
            joined.go(Motion::Up, 1);
            joined.go(Motion::LineStart, 1);
            joined.go(Motion::Right, square);
            joined
        };
        // Back from the closing one the cursor rests on the opening
        // one, and that was a jump.
        let joined = on_square(8);
        let (text, _) = joined.operated(Taken::By(Motion::Match), 1).expect("y %");
        assert_eq!(text, "(a b)", "what y % copied from the closing one");
        assert_eq!(here(&joined), at(4, reads), "where y % rests");
        assert_eq!(joined.jump(SQUARE), Ok(()), "y % back left no place");
        assert_eq!(here(&joined), at(8, reads), "back from y %");
        // On from the opening one it stays, and leaves none.
        let joined = on_square(4);
        let (text, _) = joined.operated(Taken::By(Motion::Match), 1).expect("y %");
        assert_eq!(text, "(a b)", "what y % copied from the opening one");
        assert_eq!(here(&joined), at(4, reads), "y % on moved the cursor");
        assert_eq!(joined.jump(LINE), NONE_YET, "y % on left a place");
    }

    #[test]
    fn y_to_a_mark_copies_up_to_it_and_is_a_jump_from_where_he_stood() {
        let joined = on_line_58();
        let named = |letter, square| Jump::Named { letter, square };
        let copied = |text: &str, picked| Ok(Some((text.to_owned(), picked)));
        // With no such place nothing is copied, why is said, the
        // cursor stays and no place is left.
        assert_eq!(
            joined.operated_to(named('a', false)),
            Err("E20: Mark not set")
        );
        assert_eq!(joined.operated_to(SQUARE), Err("no jump made here yet"));
        assert_eq!(here(&joined), at(3, "line 58"), "it went somewhere");
        assert_eq!(joined.jump(LINE), NONE_YET, "it left a place");
        joined.scroll(Move::Top);
        joined.go(Motion::Down, 1);
        joined.mark(Some('a'));
        joined.go(Motion::Down, 2);
        joined.go(Motion::Right, 2);
        // By a quote it's whole lines, and from below the mark the
        // cursor rests on the first letter of the mark's line.
        let lines = copied("line 2\nline 3\nline 4\n", Picked::Lines(3));
        assert_eq!(joined.operated_to(named('a', false)), lines);
        assert_eq!(here(&joined), at(0, "line 2"));
        // It was a jump from where he stood.
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(5, "line 4"));
        // By a backtick it's what stands before the later square,
        // and from before the mark the cursor stays.
        joined.go(Motion::Up, 3);
        let letters = copied("1\nlin", Picked::Lines(2));
        assert_eq!(joined.operated_to(named('a', true)), letters);
        assert_eq!(here(&joined), at(5, "line 1"));
        // A jump that left him where he was leaves the place before
        // it as the one to go back to, as Vim's does.
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(0, "line 2"));
        // To where the last jump was made from, by the key twice:
        // up to a line's first square is to the end of the line
        // before, as his editor's is.
        let back = copied("1", Picked::Characters(1));
        assert_eq!(joined.operated_to(SQUARE), back);
        assert_eq!(here(&joined), at(5, "line 1"));
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(0, "line 2"));
        // And nothing where the place is the square he stands on.
        joined.mark(Some('b'));
        assert_eq!(joined.operated_to(named('b', true)), Ok(None));
    }

    #[test]
    fn a_jump_to_the_square_he_stands_on_leaves_the_place_to_go_back_to_as_it_was() {
        let joined = on_line_58();
        joined.scroll(Move::Top);
        joined.mark(Some('a'));
        // To the mark he stands on: line 58 is still where the last
        // jump was made from.
        assert_eq!(
            joined.jump(Jump::Named {
                letter: 'a',
                square: true
            }),
            Ok(())
        );
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 58"));
        // And so with the mark's key twice: marked three squares in,
        // from the line's first letter it goes nowhere and leaves
        // the square marked as the one to go back to.
        joined.mark(None);
        joined.go(Motion::LineStart, 1);
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined), at(0, "line 58"));
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 58"));
    }

    #[test]
    fn control_o_walks_back_through_the_places_jumped_from_and_control_i_on_again() {
        let joined = on_line_58();
        assert_eq!(joined.jump(BACK), NONE_OLDER);
        assert_eq!(joined.jump(ON), NONE_NEWER);
        joined.scroll(Move::Top);
        joined.scroll(Move::Line(30));
        joined.scroll(Move::Bottom);
        assert_eq!(here(&joined).1, "end");
        let walked = |way: Jump| {
            let mut walked = Vec::new();
            while joined.jump(way).is_ok() {
                walked.push(here(&joined).1);
            }
            walked
        };
        assert_eq!(walked(BACK), ["line 30", "line 1", "line 58"]);
        assert_eq!(joined.jump(BACK), NONE_OLDER);
        assert_eq!(here(&joined), at(3, "line 58"), "the square it left");
        // Where the walk began is the last place on from there.
        assert_eq!(walked(ON), ["line 1", "line 30", "end"]);
        assert_eq!(joined.jump(ON), NONE_NEWER);
        // A count is that many places, and goes nowhere past an end.
        let thrice = |back| Jump::Walk { back, times: 3 };
        assert_eq!(joined.jump(thrice(true)), Ok(()));
        assert_eq!(here(&joined), at(3, "line 58"));
        assert_eq!(joined.jump(thrice(true)), NONE_OLDER);
        let four = Jump::Walk {
            back: false,
            times: 4,
        };
        assert_eq!(joined.jump(four), NONE_NEWER);
        assert_eq!(here(&joined), at(3, "line 58"), "it went part of the way");
        assert_eq!(joined.jump(thrice(false)), Ok(()));
        assert_eq!(here(&joined).1, "end");
    }

    #[test]
    fn a_place_is_where_its_line_is_once_the_cell_has_said_more() {
        let joined = on_line_58();
        // The view's going to the cell's newest as the keys go back
        // to the cell is no jump, as going to type in his editor's
        // terminal is none.
        joined.newest();
        assert_eq!(here(&joined).1, "end");
        assert_eq!(joined.jump(LINE), NONE_YET);
        joined.go(Motion::Up, 3);
        joined.scroll(Move::Top);
        joined.newest();
        joined.stand(false);
        told_until(&joined, "more");
        joined.stand(true);
        assert_eq!(here(&joined).1, "more");
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 58"));
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "more");
    }

    #[test]
    fn a_key_that_goes_nowhere_leaves_no_place_and_a_search_leaves_where_it_began() {
        let joined = on_line_58();
        let kept = |said: &str| Seek::Keeps {
            said: said.to_owned(),
            back: true,
        };
        let found = joined.seek(&kept("no such words"));
        assert_eq!(found, Some(Found::Nowhere("no such words".to_owned())));
        joined.seek(&Seek::Again {
            turned: false,
            times: 1,
        });
        // More paragraphs than there are, and no bracket to go from.
        joined.go(Motion::ParagraphOn, 9);
        joined.go(Motion::Match, 1);
        joined.scroll(Move::Percent(101));
        assert_eq!(
            here(&joined),
            at(3, "line 58"),
            "one of them went somewhere"
        );
        assert_eq!(joined.jump(LINE), NONE_YET);
        assert_eq!(joined.jump(BACK), NONE_OLDER);
        // A search being typed shows its match, and kept it's a jump
        // from where it began.
        joined.seek(&Seek::Tries {
            said: "line 12".to_owned(),
            back: true,
        });
        assert_eq!(here(&joined).1, "line 12");
        assert_eq!(joined.seek(&kept("line 12")), Some(Found::At(None)));
        assert_eq!(here(&joined).1, "line 12");
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(3, "line 58"));
        // One given up is none.
        joined.seek(&Seek::Tries {
            said: "line 20".to_owned(),
            back: true,
        });
        joined.seek(&Seek::Drops);
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined).1, "line 12", "a search given up left a place");
        // A paragraph back, a row of the outline and a part of the
        // screen are jumps.
        joined.go(Motion::ParagraphBack, 1);
        assert_eq!(here(&joined).1, "line 1");
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "line 12");
        joined.goes_to(9);
        assert_eq!(here(&joined), at(0, "line 10"));
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "line 12");
        joined.part(true, 1);
        assert_ne!(here(&joined).1, "line 12", "no part to go back to");
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "line 12");
    }

    #[test]
    fn a_bracket_s_other_end_a_percent_of_the_lines_and_a_row_of_the_view_are_jumps() {
        let script = "printf 'a (b c) d'; sleep 30";
        let (joined, _, _) = shown_in(script, "d", TALL);
        joined.stand(true);
        joined.go(Motion::LineStart, 1);
        joined.go(Motion::Match, 1);
        assert_eq!(here(&joined), at(6, "a (b c) d"));
        assert_eq!(joined.jump(SQUARE), Ok(()));
        assert_eq!(here(&joined), at(0, "a (b c) d"));
        let joined = on_line_58();
        joined.scroll(Move::Percent(50));
        assert_eq!(here(&joined).1, "line 31");
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "line 58");
        joined.scroll(Move::Onto(Put::Top, 1));
        assert_ne!(here(&joined).1, "line 58", "H went nowhere");
        joined.go(Motion::Down, 1);
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "line 58");
    }

    #[test]
    fn a_jump_into_a_closed_fold_opens_it_and_a_selection_s_end_goes_with_one() {
        let joined = on_the_first_box();
        joined.go(Motion::Down, 2);
        assert_eq!(here(&joined).1, "and this");
        joined.scroll(Move::Bottom);
        assert!(joined.fold(Fold::CloseAll), "every fold wasn't closed");
        assert_eq!(read(&joined)[..4], ["one", CLOSED, "two", LAST]);
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(here(&joined).1, "and this");
        assert_eq!(read(&joined)[4..], ["two", LAST], "the rows under it");
        // A selection's end goes where a jump does.
        let joined = on_line_58();
        joined.select(Span::Lines);
        joined.scroll(Move::Top);
        assert_eq!(joined.picked(), Some(Picked::Lines(58)));
        assert_eq!(joined.jump(LINE), Ok(()));
        assert_eq!(joined.picked(), Some(Picked::Lines(1)));
        assert_eq!(joined.jump(BACK), Ok(()));
        assert_eq!(joined.picked(), Some(Picked::Lines(58)));
    }
}
