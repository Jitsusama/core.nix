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
//! and only if the cell asked.

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

    use super::super::tests::pi;
    use super::super::{Does, Mode, Modes, Move, Step};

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
        assert_eq!(
            took(&mut modes, MouseEventKind::Down(left), pi_s()),
            Vec::new(),
            "a cell was sent a button while the keys were the window's"
        );
    }
}
