//! What the mouse does in each mode, so a wheel scrolls what Joel is
//! looking at. Over a cell that asked its terminal for the mouse, as
//! pi does, the wheel is the cell's, whoever has the keys: such a cell
//! draws on its other screen, which has no lines above it for the
//! window to scroll, and scrolls what it shows itself. Over a cell on
//! its other screen that asked for none, the wheel is arrows, as his
//! terminal makes it there, so a pager scrolls. Over a cell's own
//! lines it scrolls them as Ctrl+Y and Ctrl+E do, by the three lines
//! his editor's wheel goes, and takes the keys from the cell first,
//! since those lines are read with the window's keys. In a finder it
//! moves the choice. A button is the cell's only while the keys are,
//! and only if the cell asked. While the keys are the window's over
//! a cell, the left button pressed puts Normal's cursor on the square
//! under it, as a click does in his editor, whatever the cell asked.

use alacritty_terminal::term::TermMode;
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::{Does, Mode, Modes, Move, Step};
use crate::{keys, mouse};

/// How many lines one turn of the wheel scrolls a cell's own: his
/// editor's `mousescroll`, as it comes.
const LINES: i32 = 3;

impl Modes {
    /// Takes what the mouse did over the cell, and says what it does.
    pub(super) fn pointed(&mut self, pointed: MouseEvent, cell: TermMode) -> Vec<Does> {
        let back = match pointed.kind {
            MouseEventKind::ScrollUp => true,
            MouseEventKind::ScrollDown => false,
            // A button, or the wheel turned sideways: the cell's
            // while the keys are. While they're the window's the left
            // button pressed places Normal's cursor, and nothing of
            // the window's goes by the rest.
            _ if self.mode == Mode::Cell => return sent(pointed, cell),
            MouseEventKind::Down(MouseButton::Left)
                if self.mode == Mode::Normal && pointed.modifiers.is_empty() =>
            {
                return self.placed(pointed);
            }
            _ => return Vec::new(),
        };
        match self.mode {
            Mode::Cell | Mode::Normal => self.wheeled(back, pointed, cell),
            Mode::Find(_) | Mode::Listed(_) => {
                vec![Does::Choose(Step::By(if back { -1 } else { 1 }))]
            }
            Mode::Command(_) | Mode::Search { .. } => Vec::new(),
        }
    }

    /// What the left button does pressed over the cell while the keys
    /// are the window's: Normal's cursor goes to the square under it,
    /// and a selection, a count and a key waiting for its second end
    /// there, as his editor's click ends them.
    fn placed(&mut self, pointed: MouseEvent) -> Vec<Does> {
        self.unled();
        self.selects = None;
        self.note = None;
        vec![Does::Point {
            column: pointed.column,
            row: pointed.row,
        }]
    }

    /// What the wheel does turned over the cell, back or on.
    fn wheeled(&mut self, back: bool, pointed: MouseEvent, cell: TermMode) -> Vec<Does> {
        if cell.intersects(TermMode::MOUSE_MODE) {
            return sent(pointed, cell);
        }
        if cell.contains(TermMode::ALT_SCREEN) {
            // One arrow a turn, as his terminal sends them: it has
            // counted the lines already.
            let arrow = if back { KeyCode::Up } else { KeyCode::Down };
            let arrow = Event::Key(KeyEvent::new(arrow, KeyModifiers::NONE));
            return keys::typed(&arrow, cell)
                .filter(|_| cell.contains(TermMode::ALTERNATE_SCROLL))
                .map(Does::Send)
                .into_iter()
                .collect();
        }
        // The keys are taken as Shift+Escape takes them: whatever was
        // held for the cell behind Ctrl+\ is let go unsent.
        self.held.clear();
        self.mode = Mode::Normal;
        vec![Does::Scroll(Move::Lines(if back { LINES } else { -LINES }))]
    }
}

/// What the mouse did, sent to a cell that asked to hear it.
fn sent(pointed: MouseEvent, cell: TermMode) -> Vec<Does> {
    mouse::spelt(pointed, cell)
        .map(Does::Send)
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

    use super::super::tests::{letter, noted, pi};
    use super::super::{Does, Mode, Modes, Motion, Move, Step};
    use crate::pressed::{CONTROL, NONE, key};

    /// The mouse doing `kind` at the fifth column of the third row.
    fn mouse(kind: MouseEventKind) -> Event {
        Event::Mouse(MouseEvent {
            kind,
            column: 4,
            row: 2,
            modifiers: KeyModifiers::NONE,
        })
    }

    /// The modes pi asks of its terminal: its other screen, and there
    /// a button pressed, let go or dragged, each spelt xterm's new way.
    fn pi_s() -> TermMode {
        pi() | TermMode::ALT_SCREEN
            | TermMode::MOUSE_REPORT_CLICK
            | TermMode::MOUSE_DRAG
            | TermMode::SGR_MOUSE
    }

    fn took(modes: &mut Modes, kind: MouseEventKind, cell: TermMode) -> Vec<Does> {
        modes.take(&mouse(kind), cell, Instant::now())
    }

    fn in_mode(mode: Mode) -> Modes {
        Modes {
            mode,
            ..Modes::default()
        }
    }

    #[test]
    fn a_wheel_over_a_cell_that_asked_for_the_mouse_is_the_cell_s_whoever_has_the_keys() {
        for mode in [Mode::Cell, Mode::Normal] {
            let mut modes = in_mode(mode.clone());
            for (kind, spelt) in [
                (MouseEventKind::ScrollUp, "\u{1b}[<64;5;3M"),
                (MouseEventKind::ScrollDown, "\u{1b}[<65;5;3M"),
            ] {
                assert_eq!(
                    took(&mut modes, kind, pi_s()),
                    vec![Does::Send(spelt.as_bytes().to_vec())],
                    "{kind:?} in {mode:?} wasn't sent to the cell as its terminal spells it"
                );
            }
            assert_eq!(modes.mode, mode, "a wheel the cell took moved the keys");
        }
    }

    #[test]
    fn a_wheel_over_a_cell_s_own_lines_scrolls_them_and_takes_the_keys() {
        let mut modes = Modes::default();
        assert_eq!(
            took(&mut modes, MouseEventKind::ScrollUp, TermMode::empty()),
            vec![Does::Scroll(Move::Lines(3))],
            "the wheel turned back didn't scroll back by three lines"
        );
        assert_eq!(modes.mode, Mode::Normal, "the cell kept the keys");
        assert_eq!(
            took(&mut modes, MouseEventKind::ScrollDown, TermMode::empty()),
            vec![Does::Scroll(Move::Lines(-3))],
            "the wheel turned on didn't scroll on by three lines"
        );
        assert_eq!(modes.mode, Mode::Normal, "a wheel gave the keys back");
    }

    #[test]
    fn a_wheel_that_takes_the_keys_lets_go_what_was_held_for_the_cell() {
        let now = Instant::now();
        let mut modes = Modes::default();
        let first = key(KeyCode::Char('\\'), CONTROL);
        assert_eq!(modes.take(&first, TermMode::empty(), now), []);
        took(&mut modes, MouseEventKind::ScrollUp, TermMode::empty());
        assert_eq!(modes.mode, Mode::Normal, "the cell kept the keys");
        let gives = key(KeyCode::Char('i'), NONE);
        modes.take(&gives, TermMode::empty(), now);
        assert_eq!(modes.mode, Mode::Cell, "i didn't give the keys back");
        let typed = key(KeyCode::Char('x'), NONE);
        assert_eq!(
            modes.take(&typed, TermMode::empty(), now),
            vec![Does::Send(b"x".to_vec())],
            "the cell was sent a key held before the wheel took the keys"
        );
    }

    #[test]
    fn a_wheel_over_another_screen_that_asked_for_no_mouse_is_an_arrow() {
        let pager = TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL;
        for mode in [Mode::Cell, Mode::Normal] {
            let mut modes = in_mode(mode.clone());
            for (kind, cell, spelt) in [
                (MouseEventKind::ScrollUp, pager, "\u{1b}[A"),
                (MouseEventKind::ScrollDown, pager, "\u{1b}[B"),
                (
                    MouseEventKind::ScrollUp,
                    pager | TermMode::APP_CURSOR,
                    "\u{1b}OA",
                ),
            ] {
                assert_eq!(
                    took(&mut modes, kind, cell),
                    vec![Does::Send(spelt.as_bytes().to_vec())],
                    "{kind:?} in {mode:?} wasn't the arrow a pager reads"
                );
            }
            assert_eq!(
                took(&mut modes, MouseEventKind::ScrollUp, TermMode::ALT_SCREEN),
                Vec::new(),
                "a cell that asked for no arrows of a wheel was sent one"
            );
            assert_eq!(modes.mode, mode, "a wheel that was arrows moved the keys");
        }
    }

    #[test]
    fn a_wheel_in_a_finder_moves_its_choice_a_row() {
        for mode in [Mode::Find(String::new()), Mode::Listed(String::new())] {
            let mut modes = in_mode(mode.clone());
            assert_eq!(
                took(&mut modes, MouseEventKind::ScrollUp, pi_s()),
                vec![Does::Choose(Step::By(-1))],
                "the wheel turned back in {mode:?} didn't choose the row above"
            );
            assert_eq!(
                took(&mut modes, MouseEventKind::ScrollDown, pi_s()),
                vec![Does::Choose(Step::By(1))],
                "the wheel turned on in {mode:?} didn't choose the row below"
            );
            assert_eq!(modes.mode, mode, "a wheel closed the finder");
        }
    }

    #[test]
    fn a_wheel_over_a_line_being_typed_does_nothing() {
        let typing = [
            Mode::Command("b".to_owned()),
            Mode::Search {
                typed: "b".to_owned(),
                back: false,
            },
        ];
        for mode in typing {
            let mut modes = in_mode(mode.clone());
            for cell in [pi_s(), TermMode::empty()] {
                assert_eq!(
                    took(&mut modes, MouseEventKind::ScrollUp, cell),
                    Vec::new(),
                    "a wheel did something while {mode:?} was typed"
                );
            }
            assert_eq!(modes.mode, mode, "a wheel ended what was being typed");
        }
    }

    #[test]
    fn a_button_is_the_cell_s_only_while_the_keys_are_and_only_if_it_asked() {
        let left = MouseButton::Left;
        let mut modes = Modes::default();
        for (kind, spelt) in [
            (MouseEventKind::Down(left), "\u{1b}[<0;5;3M"),
            (MouseEventKind::Drag(left), "\u{1b}[<32;5;3M"),
            (MouseEventKind::Up(left), "\u{1b}[<0;5;3m"),
        ] {
            assert_eq!(
                took(&mut modes, kind, pi_s()),
                vec![Does::Send(spelt.as_bytes().to_vec())],
                "{kind:?} wasn't sent to the cell that has the keys"
            );
        }
        assert_eq!(
            took(&mut modes, MouseEventKind::Down(left), TermMode::empty()),
            Vec::new(),
            "a cell that asked for no mouse was sent a button"
        );
        assert_eq!(modes.mode, Mode::Cell, "a button took the keys");
        let mut modes = in_mode(Mode::Normal);
        for kind in [MouseEventKind::Drag(left), MouseEventKind::Up(left)] {
            assert_eq!(
                took(&mut modes, kind, pi_s()),
                Vec::new(),
                "a cell was sent {kind:?} while the keys were the window's"
            );
        }
    }

    #[test]
    fn the_left_button_pressed_in_normal_puts_its_cursor_there_and_ends_what_waited() {
        let left = MouseEventKind::Down(MouseButton::Left);
        let there = vec![Does::Point { column: 4, row: 2 }];
        // Whatever the cell asked of its terminal: the keys are the
        // window's, and so is the button.
        for cell in [TermMode::empty(), pi_s()] {
            let mut modes = in_mode(Mode::Normal);
            assert_eq!(took(&mut modes, left, cell), there, "over {cell:?}");
            assert_eq!(modes.mode, Mode::Normal, "a click left Normal");
        }
        // A selection ends at it, as his editor's does, and so do a
        // count and a key that waited for its second.
        let mut modes = in_mode(Mode::Normal);
        let now = Instant::now();
        modes.take(&letter('v'), TermMode::empty(), now);
        assert!(modes.selects().is_some(), "v selected nothing");
        assert_eq!(took(&mut modes, left, TermMode::empty()), there);
        assert_eq!(modes.selects(), None, "a click left the selection");
        for waiting in ['3', 'g'] {
            modes.take(&letter(waiting), TermMode::empty(), now);
        }
        assert_eq!(noted(&modes), ["3g"], "what waits isn't said");
        assert_eq!(took(&mut modes, left, TermMode::empty()), there);
        assert!(noted(&modes).is_empty(), "what waited is said still");
        let after = modes.take(&letter('j'), TermMode::empty(), now);
        assert_eq!(after, [Does::Go(Motion::Down, 1)], "they outlived a click");
        // The other buttons, the left one held with a modifier, and
        // any button outside Normal place nothing.
        let held = Event::Mouse(MouseEvent {
            kind: left,
            column: 4,
            row: 2,
            modifiers: KeyModifiers::CONTROL,
        });
        assert_eq!(modes.take(&held, TermMode::empty(), now), []);
        for button in [MouseButton::Right, MouseButton::Middle] {
            let other = MouseEventKind::Down(button);
            assert_eq!(took(&mut modes, other, TermMode::empty()), [], "{button:?}");
        }
        for mode in [Mode::Find(String::new()), Mode::Listed(String::new())] {
            let mut modes = in_mode(mode.clone());
            assert_eq!(took(&mut modes, left, TermMode::empty()), [], "in {mode:?}");
        }
    }
}
