//! The mouse: how much of it the window asks its own terminal to say,
//! where on the window what it says was done, and how that is spelt
//! for a cell that asked its terminal for the mouse. A terminal asked
//! for none makes the wheel arrows on the window's other screen, which
//! went to the cell as keys and scrolled nothing, so the window always
//! asks for the wheel and the buttons. The cost is his terminal's own:
//! it selects by a drag only with Shift held while a program has the
//! mouse, here as under pi in a window of its own.

use std::fmt;

use alacritty_terminal::term::TermMode;
use crossterm::Command;
use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

/// What begins each thing said to a terminal here, the bracket after
/// it: a request of the terminal or a report to a cell, and no ink,
/// which is the kit's pen's to draw.
const ESCAPE: char = '\u{1b}';

/// How much of the mouse the window's terminal is asked to say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asked {
    /// None of it, as a terminal comes and as it's given back.
    #[default]
    Nothing,
    /// The wheel, and each button pressed or let go.
    Buttons,
    /// Those, and where it goes while a button is held.
    Drags,
    /// Those, and wherever it goes.
    Moves,
}

/// What the window's own terminal is asked to say of the mouse, given
/// what the cell asked of its: the wheel and the buttons always, since
/// the wheel is the window's to scroll by, and where the mouse goes
/// only as far as the cell wants to hear it.
pub fn asked_of_terminal(mode: TermMode) -> Asked {
    if mode.contains(TermMode::MOUSE_MOTION) {
        Asked::Moves
    } else if mode.contains(TermMode::MOUSE_DRAG) {
        Asked::Drags
    } else {
        Asked::Buttons
    }
}

impl Command for Asked {
    /// A terminal keeps the last of the three it was asked for, and
    /// one that keeps each apart says the most of them; so what's
    /// asked for no longer is unasked first. Each is spelt xterm's
    /// newer way, which crossterm reads at any column.
    fn write_ansi(&self, written: &mut impl fmt::Write) -> fmt::Result {
        // Each of xterm's private modes said, and whether it's set.
        let says: &[(u16, bool)] = match self {
            Self::Nothing => &[(1003, false), (1002, false), (1000, false), (1006, false)],
            Self::Buttons => &[(1003, false), (1002, false), (1000, true), (1006, true)],
            Self::Drags => &[(1003, false), (1002, true), (1006, true)],
            Self::Moves => &[(1003, true), (1006, true)],
        };
        says.iter().try_for_each(|(mode, set)| {
            let ends = if *set { 'h' } else { 'l' };
            write!(written, "{ESCAPE}[?{mode}{ends}")
        })
    }
}

/// Whether the wheel was turned, any way.
fn turned(kind: MouseEventKind) -> bool {
    matches!(
        kind,
        MouseEventKind::ScrollUp
            | MouseEventKind::ScrollDown
            | MouseEventKind::ScrollLeft
            | MouseEventKind::ScrollRight
    )
}

/// What the window's terminal said, as done over a cell of `rows`
/// rows, the window's own line under them: a wheel turned on that
/// line is turned on the cell's last row, since it scrolls what is
/// over it, and a button there is nobody's. Anything but the mouse is
/// as it was said.
pub fn over(event: Event, rows: u16) -> Option<Event> {
    let Event::Mouse(mut mouse) = event else {
        return Some(event);
    };
    let last = rows.saturating_sub(1);
    if mouse.row > last && !turned(mouse.kind) {
        return None;
    }
    mouse.row = mouse.row.min(last);
    Some(Event::Mouse(mouse))
}

/// A button's number as a terminal says it.
fn number(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
    }
}

/// What the mouse did as the cell's terminal would send it in the
/// cell's modes; nothing for what the cell didn't ask to hear, as
/// where the mouse goes with no button held, or for a place the
/// older spelling has no byte for.
pub fn spelt(mouse: MouseEvent, mode: TermMode) -> Option<Vec<u8>> {
    let dragged = mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION);
    let (did, pressed) = match mouse.kind {
        MouseEventKind::Down(button) => (number(button), true),
        MouseEventKind::Up(button) => (number(button), false),
        MouseEventKind::Drag(button) if dragged => (number(button) + 32, true),
        MouseEventKind::Moved if mode.contains(TermMode::MOUSE_MOTION) => (35, true),
        MouseEventKind::Drag(_) | MouseEventKind::Moved => return None,
        MouseEventKind::ScrollUp => (64, true),
        MouseEventKind::ScrollDown => (65, true),
        MouseEventKind::ScrollLeft => (66, true),
        MouseEventKind::ScrollRight => (67, true),
    };
    if !mode.intersects(TermMode::MOUSE_MODE) {
        return None;
    }
    let held: u8 = [
        (KeyModifiers::SHIFT, 4),
        (KeyModifiers::ALT, 8),
        (KeyModifiers::CONTROL, 16),
    ]
    .into_iter()
    .filter(|(key, _)| mouse.modifiers.contains(*key))
    .map(|(_, adds)| adds)
    .sum();
    let (column, row) = (mouse.column + 1, mouse.row + 1);
    if mode.contains(TermMode::SGR_MOUSE) {
        let ends = if pressed { 'M' } else { 'm' };
        let code = did + held;
        return Some(format!("{ESCAPE}[<{code};{column};{row}{ends}").into_bytes());
    }
    // The older spelling is a byte each, 32 added to keep it out of
    // the control codes, and says a button let go as no button.
    let code = held + if pressed { did } else { 3 };
    let byte = |place: u16| u8::try_from(place + 32).ok();
    let begins = u8::try_from(ESCAPE).ok()?;
    Some(vec![
        begins,
        b'[',
        b'M',
        code + 32,
        byte(column)?,
        byte(row)?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(kind: MouseEventKind, column: u16, row: u16, modifiers: KeyModifiers) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row,
            modifiers,
        }
    }

    fn sgr() -> TermMode {
        TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE
    }

    fn said(mouse: MouseEvent, mode: TermMode) -> Option<String> {
        spelt(mouse, mode).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }

    #[test]
    fn the_terminal_is_asked_for_as_much_of_the_mouse_as_the_cell_hears() {
        for (mode, asked, written) in [
            (
                TermMode::empty(),
                Asked::Buttons,
                "\u{1b}[?1003l\u{1b}[?1002l\u{1b}[?1000h\u{1b}[?1006h",
            ),
            (
                TermMode::MOUSE_REPORT_CLICK,
                Asked::Buttons,
                "\u{1b}[?1003l\u{1b}[?1002l\u{1b}[?1000h\u{1b}[?1006h",
            ),
            (
                TermMode::MOUSE_DRAG,
                Asked::Drags,
                "\u{1b}[?1003l\u{1b}[?1002h\u{1b}[?1006h",
            ),
            (
                TermMode::MOUSE_MOTION,
                Asked::Moves,
                "\u{1b}[?1003h\u{1b}[?1006h",
            ),
        ] {
            assert_eq!(asked_of_terminal(mode), asked, "for a cell in {mode:?}");
            let mut asks = String::new();
            asked.write_ansi(&mut asks).expect("a string is written to");
            assert_eq!(asks, written, "{asked:?} was asked for otherwise");
        }
        let mut gives = String::new();
        Asked::default()
            .write_ansi(&mut gives)
            .expect("a string is written to");
        assert_eq!(
            gives, "\u{1b}[?1003l\u{1b}[?1002l\u{1b}[?1000l\u{1b}[?1006l",
            "a terminal given back still says something of the mouse"
        );
    }

    #[test]
    fn a_wheel_on_the_window_s_line_is_on_the_cell_s_last_row_and_a_button_there_is_nobody_s() {
        let none = KeyModifiers::NONE;
        let turned = at(MouseEventKind::ScrollLeft, 4, 7, none);
        assert_eq!(
            over(Event::Mouse(turned), 7),
            Some(Event::Mouse(at(MouseEventKind::ScrollLeft, 4, 6, none))),
            "a wheel turned under the cell wasn't turned on its last row"
        );
        let pressed = MouseEventKind::Down(MouseButton::Left);
        assert_eq!(
            over(Event::Mouse(at(pressed, 4, 7, none)), 7),
            None,
            "a button on the window's line was somebody's"
        );
        for event in [
            Event::Mouse(at(pressed, 4, 6, none)),
            Event::Mouse(at(MouseEventKind::ScrollUp, 4, 0, none)),
            Event::FocusGained,
        ] {
            assert_eq!(
                over(event.clone(), 7),
                Some(event.clone()),
                "{event:?} over the cell wasn't as it was said"
            );
        }
    }

    #[test]
    fn the_mouse_is_spelt_xterm_s_newer_way_for_a_cell_that_asked_for_it() {
        let none = KeyModifiers::NONE;
        let every = KeyModifiers::SHIFT | KeyModifiers::ALT | KeyModifiers::CONTROL;
        let motion = sgr() | TermMode::MOUSE_MOTION;
        for (kind, modifiers, mode, wanted) in [
            (
                MouseEventKind::Down(MouseButton::Left),
                none,
                sgr(),
                "[<0;10;4M",
            ),
            (
                MouseEventKind::Down(MouseButton::Middle),
                none,
                sgr(),
                "[<1;10;4M",
            ),
            (
                MouseEventKind::Up(MouseButton::Right),
                none,
                sgr(),
                "[<2;10;4m",
            ),
            (MouseEventKind::ScrollUp, none, sgr(), "[<64;10;4M"),
            (MouseEventKind::ScrollDown, none, sgr(), "[<65;10;4M"),
            (MouseEventKind::ScrollLeft, none, sgr(), "[<66;10;4M"),
            (MouseEventKind::ScrollRight, none, sgr(), "[<67;10;4M"),
            (
                MouseEventKind::ScrollUp,
                KeyModifiers::SHIFT,
                sgr(),
                "[<68;10;4M",
            ),
            (
                MouseEventKind::ScrollUp,
                KeyModifiers::ALT,
                sgr(),
                "[<72;10;4M",
            ),
            (
                MouseEventKind::ScrollUp,
                KeyModifiers::CONTROL,
                sgr(),
                "[<80;10;4M",
            ),
            (MouseEventKind::ScrollUp, every, sgr(), "[<92;10;4M"),
            (
                MouseEventKind::Drag(MouseButton::Right),
                none,
                motion,
                "[<34;10;4M",
            ),
            (MouseEventKind::Moved, none, motion, "[<35;10;4M"),
        ] {
            assert_eq!(
                said(at(kind, 9, 3, modifiers), mode),
                Some(format!("\u{1b}{wanted}")),
                "{kind:?} with {modifiers:?} held"
            );
        }
    }

    #[test]
    fn a_cell_hears_of_the_mouse_only_what_it_asked_to() {
        let none = KeyModifiers::NONE;
        let drags = sgr() | TermMode::MOUSE_DRAG;
        let dragged = at(MouseEventKind::Drag(MouseButton::Left), 9, 3, none);
        let moved = at(MouseEventKind::Moved, 9, 3, none);
        let pressed = at(MouseEventKind::Down(MouseButton::Left), 9, 3, none);
        assert_eq!(
            said(dragged, drags),
            Some("\u{1b}[<32;10;4M".to_owned()),
            "a cell that asked for drags wasn't sent one"
        );
        for (mouse, mode, what) in [
            (dragged, sgr(), "a drag it asked for no word of"),
            (moved, drags, "where the mouse went with no button held"),
            (
                pressed,
                TermMode::SGR_MOUSE,
                "a button, having asked for none",
            ),
            (pressed, TermMode::empty(), "a button, having asked nothing"),
        ] {
            assert_eq!(said(mouse, mode), None, "a cell was sent {what}");
        }
    }

    #[test]
    fn the_mouse_is_spelt_the_older_way_for_a_cell_that_asked_for_no_newer() {
        let none = KeyModifiers::NONE;
        let old = TermMode::MOUSE_REPORT_CLICK;
        for (kind, modifiers, column, wanted) in [
            // 32 is added to each: a space is button 0, `*` column 10
            // and `$` row 4.
            (
                MouseEventKind::Down(MouseButton::Left),
                none,
                9,
                Some(" *$"),
            ),
            (MouseEventKind::Up(MouseButton::Left), none, 9, Some("#*$")),
            (
                MouseEventKind::Up(MouseButton::Left),
                KeyModifiers::CONTROL,
                9,
                Some("3*$"),
            ),
            (MouseEventKind::ScrollUp, none, 9, Some("`*$")),
            // The last column a byte says, and the first it doesn't.
            (MouseEventKind::ScrollUp, none, 222, Some("`\u{ff}$")),
            (MouseEventKind::ScrollUp, none, 223, None),
        ] {
            let wanted = wanted.map(|wanted: &str| {
                let byte = |place| u8::try_from(u32::from(place)).expect("a byte");
                let places = wanted.chars().map(byte);
                [0x1b, b'[', b'M'].into_iter().chain(places).collect()
            });
            assert_eq!(
                spelt(at(kind, column, 3, modifiers), old),
                wanted,
                "{kind:?} at column {column} with {modifiers:?} held"
            );
        }
        assert_eq!(
            spelt(at(MouseEventKind::ScrollUp, 9, 223, none), old),
            None,
            "a row past the last a byte says was spelt"
        );
    }
}
