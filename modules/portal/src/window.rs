//! The window: one cell's own terminal the full width, the portal's one
//! line under it, and nothing beside either. It hears three things on one
//! channel, the window's terminal (keys, a paste, a new size), the cell's
//! screen (it drew, it asked its terminal something, it went) and the
//! node (a cell moved), and after each it draws the whole window again as
//! one frame, of which only the squares that changed reach the terminal.

use std::io::{self, Stdout, Write, stdout};
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use alacritty_terminal::event::Event as Said;
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::ClipboardType;
use alacritty_terminal::vte::ansi::{NamedColor, Rgb};
use crossterm::clipboard::CopyToClipboard;
use crossterm::cursor::{Hide, SetCursorStyle, Show};
use crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, EnableBracketedPaste, EnableFocusChange,
    Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::style::{Color, Print};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen, SetTitle};
use crossterm::{execute, queue};
use daemon_serve::watch::Held;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::cell::{Joined, Size};
use crate::cells::{self, Cell};
use crate::frame::{Caret, Frame, Shape};
use crate::keys;
use crate::line::{self, Says};
use crate::modes::{Does, Mode, Modes, Move};
use crate::node::Heard;
use crate::theme::Theme;

/// The least time between two frames, so a cell pouring out lines is
/// drawn as often as a screen shows and no oftener.
const PACE: Duration = Duration::from_millis(8);
/// The most things heard before a frame is drawn whatever is still
/// waiting, so a cell that never pauses can't hold the window still.
const HEARD: usize = 512;

/// One thing the window hears.
pub enum Told {
    Terminal(Event),
    Cell(Said),
    Node(Heard),
    /// A signal asked the window to close.
    Stop,
}

/// What a window opens on.
pub struct Opens {
    pub cell: Cell,
    /// The words that join the cell.
    pub words: Vec<String>,
    /// The node's cells, as the watch first said them.
    pub held: Held,
    pub theme: Theme,
}

/// How a window ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Joel closed it; the cell runs on.
    Left,
    /// The join ended by itself, with the code its program ended with,
    /// where it said one.
    Went(Option<i32>),
}

pub struct Window<Out: Write> {
    out: Out,
    theme: Theme,
    cell: Cell,
    held: Held,
    /// Whether the node is answering, so the counts are now's.
    answering: bool,
    joined: Joined,
    modes: Modes,
    columns: u16,
    rows: u16,
    last: Option<Frame>,
    /// What the window's terminal is asked to report of its keys now.
    asked: KeyboardEnhancementFlags,
    /// The code the join's program ended with.
    went: Option<i32>,
}

/// The room the cell has in a window: all of it but the portal's line.
fn room(columns: u16, rows: u16, square: (u16, u16)) -> Size {
    Size {
        columns: columns.max(1),
        rows: rows.saturating_sub(1).max(1),
        square,
    }
}

impl<Out: Write> Window<Out> {
    /// Joins the cell in a window of `columns` by `rows`, drawing on
    /// `out`, with everything its screen says handed to `tell`.
    ///
    /// # Errors
    ///
    /// The words that join the cell couldn't be run.
    pub fn open(
        out: Out,
        opens: Opens,
        (columns, rows): (u16, u16),
        square: (u16, u16),
        tell: Sender<Told>,
    ) -> io::Result<Self> {
        let joined = Joined::start(&opens.words, room(columns, rows, square), move |said| {
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Cell(said));
        })?;
        Ok(Self {
            out,
            theme: opens.theme,
            cell: opens.cell,
            held: opens.held,
            answering: true,
            joined,
            modes: Modes::default(),
            columns,
            rows,
            last: None,
            asked: keys::asked_of_terminal(alacritty_terminal::term::TermMode::empty()),
            went: None,
        })
    }

    /// Takes one thing heard, and says how the window ended if that
    /// ended it.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub fn hear(&mut self, told: Told) -> io::Result<Option<Ended>> {
        match told {
            Told::Stop => return Ok(Some(Ended::Left)),
            Told::Terminal(Event::Resize(columns, rows)) => {
                (self.columns, self.rows) = (columns, rows);
                let square = self.joined.size().square;
                self.joined.resize(room(columns, rows, square));
                self.last = None;
            }
            Told::Terminal(event) => {
                for does in self.modes.take(&event, self.joined.mode(), Instant::now()) {
                    match does {
                        Does::Send(bytes) => self.joined.write(bytes),
                        Does::Scroll(by) => self.joined.scroll(self.scroll(by)),
                        Does::Leave => return Ok(Some(Ended::Left)),
                    }
                }
            }
            Told::Cell(said) => return self.said(said),
            Told::Node(Heard::Answer(answer)) => {
                self.held.took(&answer);
                self.answering = true;
                if let Some(cell) = cells::at(&self.held, &self.cell.address) {
                    self.cell = cell;
                }
            }
            Told::Node(Heard::Silent) => self.answering = false,
        }
        Ok(None)
    }

    fn scroll(&self, by: Move) -> Scroll {
        let half = i32::from((self.joined.size().rows / 2).max(1));
        match by {
            Move::Lines(lines) => Scroll::Delta(lines),
            Move::Half { back: true } => Scroll::Delta(half),
            Move::Half { back: false } => Scroll::Delta(-half),
            Move::Screen { back: true } => Scroll::PageUp,
            Move::Screen { back: false } => Scroll::PageDown,
            Move::Top => Scroll::Top,
            Move::Bottom => Scroll::Bottom,
        }
    }

    /// Answers what the cell's screen said: what it asks of its terminal
    /// is answered as a terminal would, or handed on to the window's.
    fn said(&mut self, said: Said) -> io::Result<Option<Ended>> {
        match said {
            Said::PtyWrite(answer) => self.joined.write(answer.into_bytes()),
            Said::TextAreaSizeRequest(answer) => {
                let size = self.joined.size();
                self.joined.write(answer(size.window()).into_bytes());
            }
            Said::ColorRequest(place, answer) => {
                if let Some(colour) = self.colour(place) {
                    self.joined.write(answer(colour).into_bytes());
                }
            }
            Said::Title(title) => queue!(self.out, SetTitle(title))?,
            Said::ResetTitle => queue!(self.out, SetTitle(&self.cell.name))?,
            Said::Bell => queue!(self.out, Print('\u{7}'))?,
            Said::ClipboardStore(ClipboardType::Clipboard, text) => {
                queue!(self.out, CopyToClipboard::to_clipboard_from(text))?;
            }
            Said::ClipboardStore(ClipboardType::Selection, text) => {
                queue!(self.out, CopyToClipboard::to_primary_from(text))?;
            }
            Said::ChildExit(status) => self.went = status.code(),
            Said::Exit => return Ok(Some(Ended::Went(self.went))),
            // The clipboard is never read out to a cell: what Joel
            // copied is his until he pastes it.
            Said::ClipboardLoad(..)
            | Said::Wakeup
            | Said::MouseCursorDirty
            | Said::CursorBlinkingChange => {}
        }
        Ok(None)
    }

    /// The colour the cell is told a place holds: the one it set there
    /// itself, else the theme's text and background for its own, so a
    /// program asking whether it's on a dark ground is told the truth.
    fn colour(&self, place: usize) -> Option<Rgb> {
        let themed = |role: &str| match self.theme.ink(role) {
            Color::Rgb { r, g, b } => Some(Rgb { r, g, b }),
            _ => None,
        };
        self.joined.colour(place).or_else(|| {
            if place == NamedColor::Foreground as usize {
                themed("text")
            } else if place == NamedColor::Background as usize {
                themed("background")
            } else {
                None
            }
        })
    }

    /// The whole window as it should read now.
    pub fn frame(&self) -> Frame {
        let mut frame = Frame::new(self.columns, self.rows);
        let cursor = self.joined.draw(&mut frame);
        if self.rows < 2 {
            // A window of one row is all the cell's.
            frame.caret = cursor;
            return frame;
        }
        let mode = match &self.modes.mode {
            Mode::Cell => line::Mode::Cell,
            Mode::Normal => line::Mode::Normal,
            Mode::Command(typed) => line::Mode::Command(typed),
        };
        let says = Says {
            mode,
            cell: &self.cell,
            back: self.joined.back(),
            wanting: self.answering.then(|| cells::wanting(&self.held)),
            note: self.modes.note.as_deref(),
        };
        let row = self.rows - 1;
        let typing = line::draw(&mut frame, row, &says, &self.theme);
        frame.caret = match self.modes.mode {
            Mode::Cell => cursor,
            // Normal shows no caret: nothing types.
            Mode::Normal => None,
            Mode::Command(_) => typing.map(|column| Caret {
                column,
                row,
                shape: Shape::Bar,
                blinks: false,
            }),
        };
        frame
    }

    /// Draws the window as it should read now over what it last drew.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub fn draw(&mut self) -> io::Result<()> {
        let wanted = keys::asked_of_terminal(self.joined.mode());
        if wanted != self.asked {
            queue!(
                self.out,
                PopKeyboardEnhancementFlags,
                PushKeyboardEnhancementFlags(wanted)
            )?;
            self.asked = wanted;
        }
        let frame = self.frame();
        frame.draw_over(self.last.as_ref(), &mut self.out)?;
        self.last = Some(frame);
        Ok(())
    }
}

/// The window's terminal, taken for as long as this is held: raw, on its
/// other screen, saying pastes, focus and keys apart; and given back as
/// it was when this is dropped, however the window ends.
struct Terminal;

impl Terminal {
    fn take() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let taken = Self;
        execute!(
            stdout(),
            EnterAlternateScreen,
            EnableBracketedPaste,
            EnableFocusChange,
            PushKeyboardEnhancementFlags(keys::asked_of_terminal(
                alacritty_terminal::term::TermMode::empty()
            )),
            Hide
        )?;
        Ok(taken)
    }

    fn give_back() {
        // The keyboard's flags are the other screen's own, so they go
        // before it does. Nothing can be said of a terminal that won't
        // be written to, so a failure here is left.
        let _ = execute!(
            stdout(),
            PopKeyboardEnhancementFlags,
            DisableFocusChange,
            DisableBracketedPaste,
            SetCursorStyle::DefaultUserShape,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        Self::give_back();
    }
}

/// Each square's size in dots, where the terminal says it.
fn square() -> (u16, u16) {
    terminal::window_size().map_or((0, 0), |size| {
        (
            size.width / size.columns.max(1),
            size.height / size.rows.max(1),
        )
    })
}

/// Opens the window on this process's terminal and holds it until Joel
/// closes it or the join ends, `told` being everything it hears and
/// `tell` the way to say more.
///
/// # Errors
///
/// The terminal couldn't be taken or written to, or the words that join
/// the cell couldn't be run.
pub fn run(opens: Opens, tell: &Sender<Told>, told: &Receiver<Told>) -> io::Result<Ended> {
    let size = terminal::size()?;
    // The cell is joined before the terminal is taken, so words that
    // can't be run are said on the screen Joel typed them on.
    let mut window: Window<Stdout> = Window::open(stdout(), opens, size, square(), tell.clone())?;
    let mut signals = Signals::new([SIGTERM, SIGHUP, SIGINT])?;
    let stop = tell.clone();
    thread::spawn(move || {
        for _ in signals.forever() {
            let _ = stop.send(Told::Stop);
        }
    });
    // A panic gives the terminal back before it says what broke, or its
    // words would be drawn on a screen about to go.
    let said = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        Terminal::give_back();
        said(panic);
    }));
    let _terminal = Terminal::take()?;
    let keys = tell.clone();
    thread::spawn(move || {
        while let Ok(event) = event::read() {
            if keys.send(Told::Terminal(event)).is_err() {
                break;
            }
        }
        let _ = keys.send(Told::Stop);
    });
    window.draw()?;
    let mut drawn = Instant::now();
    loop {
        // Everything already waiting is heard before a frame is drawn,
        // and a frame waits out its pace for what follows close behind.
        // With nobody left to tell it anything the window is done, rather
        // than drawing for ever.
        let Ok(first) = told.recv() else {
            return Ok(Ended::Left);
        };
        let mut next = Some(first);
        let mut heard = 0;
        while let Some(one) = next.take() {
            if let Some(ended) = window.hear(one)? {
                return Ok(ended);
            }
            heard += 1;
            if heard >= HEARD {
                break;
            }
            next = told.recv_timeout(PACE.saturating_sub(drawn.elapsed())).ok();
        }
        window.draw()?;
        drawn = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use serde_json::json;
    use test_pace::Timed;

    use super::*;
    use crate::cells::Standing;

    /// How long an idle host may take over a shell's first words.
    const PATIENCE: Duration = Duration::from_secs(10);

    struct Opened {
        window: Window<Vec<u8>>,
        told: Receiver<Told>,
    }

    fn held(standing: &str) -> Held {
        let mut held = Held::default();
        held.took(&json!({"records": [
            {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
                "title": "π - Gate on a Room - core.nix", "id": "s1", "standing": standing},
            {"key": "cell:MIRROR", "kind": "cell", "type": "session", "name": "MIRROR",
                "title": "π - The Mirror Builds - world", "id": "s2", "standing": "needs-you"},
        ]}));
        held
    }

    fn opened(script: &str) -> Opened {
        let held = held("moving");
        let (tell, told) = mpsc::channel();
        let opens = Opens {
            cell: cells::at(&held, "GATE01").expect("it's held"),
            words: ["sh".to_owned(), "-c".to_owned(), script.to_owned()].to_vec(),
            held,
            theme: Theme::of(&[], &[("separator", "\u{b7}"), ("waitsOnJoel", "W")]),
        };
        let window = Window::open(Vec::new(), opens, (60, 8), (0, 0), tell).expect("a shell joins");
        Opened { window, told }
    }

    impl Opened {
        /// Hears what the cell says until the window reads as `wanted`
        /// on some row, or the window ends, and gives its rows.
        fn until(&mut self, wanted: &str) -> (Vec<String>, Option<Ended>) {
            let started = Timed::start();
            loop {
                let frame = self.window.frame();
                let rows: Vec<String> = (0..8).map(|row| frame.row_text(row)).collect();
                if rows.iter().any(|row| row.contains(wanted)) {
                    return (rows, None);
                }
                assert!(
                    started.within(PATIENCE),
                    "the window never read {wanted:?}: {rows:?}: it {}",
                    started.said(PATIENCE)
                );
                if let Ok(told) = self.told.recv_timeout(Duration::from_millis(100))
                    && let Some(ended) = self.window.hear(told).expect("it hears")
                {
                    return (rows, Some(ended));
                }
            }
        }

        fn press(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Option<Ended> {
            let key = Event::Key(KeyEvent::new(code, modifiers));
            self.window.hear(Told::Terminal(key)).expect("it hears")
        }
    }

    #[test]
    fn the_cell_has_every_row_but_the_last_which_is_the_portal_s_line() {
        let mut opened = opened("stty size; sleep 30");
        let (rows, _) = opened.until("7 60");
        assert_eq!(rows[0], "7 60", "the cell wasn't given all but one row");
        assert_eq!(
            rows[7],
            " Gate on a Room \u{b7} moving                      W 1 needs you"
        );
    }

    #[test]
    fn what_s_typed_goes_to_the_cell_and_its_cursor_is_the_window_s() {
        let mut opened = opened("read word; echo got-$word; sleep 30");
        for letter in "this".chars() {
            opened.press(KeyCode::Char(letter), KeyModifiers::NONE);
        }
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got-this");
        let caret = opened
            .window
            .frame()
            .caret
            .expect("the cell shows a cursor");
        assert_eq!((caret.column, caret.row), (0, 2));
    }

    #[test]
    fn a_cell_that_moves_is_said_on_the_line_as_the_node_says_it() {
        let mut opened = opened("sleep 30");
        let change = json!({"changed": [
            {"key": "cell:GATE01", "standing": "needs-you"},
        ]});
        opened
            .window
            .hear(Told::Node(Heard::Answer(change)))
            .expect("it hears");
        let (rows, _) = opened.until("1 more needs you");
        assert_eq!(
            rows[7],
            " W Gate on a Room \u{b7} needs you            W 1 more needs you"
        );
        opened
            .window
            .hear(Told::Node(Heard::Silent))
            .expect("it hears");
        opened.until("the node isn't answering");
    }

    #[test]
    fn a_smaller_window_gives_the_cell_a_smaller_room() {
        let mut opened = opened("trap 'stty size' WINCH; stty size; while :; do sleep 1; done");
        opened.until("7 60");
        opened
            .window
            .hear(Told::Terminal(Event::Resize(50, 6)))
            .expect("it hears");
        opened.until("5 50");
        let frame = opened.window.frame();
        assert_eq!((frame.columns, frame.rows), (50, 6));
        assert_eq!(
            frame.row_text(5),
            " Gate on a Room · moving            W 1 needs you"
        );
    }

    #[test]
    fn normal_mode_is_named_hides_the_cursor_and_closes_by_colon_q() {
        let mut opened = opened("sleep 30");
        opened.press(KeyCode::Esc, KeyModifiers::SHIFT);
        let frame = opened.window.frame();
        assert_eq!(&frame.row_text(7)[..5], " NOR ");
        assert_eq!(frame.caret, None, "normal shows a caret");
        opened.press(KeyCode::Char(':'), KeyModifiers::NONE);
        opened.press(KeyCode::Char('q'), KeyModifiers::NONE);
        let frame = opened.window.frame();
        assert_eq!(&frame.row_text(7)[..7], " CMD :q");
        assert_eq!(
            frame.caret.map(|caret| (caret.column, caret.row)),
            Some((7, 7)),
            "the caret isn't after what's typed"
        );
        assert_eq!(
            opened.press(KeyCode::Enter, KeyModifiers::NONE),
            Some(Ended::Left)
        );
    }

    #[test]
    fn a_join_that_ends_by_itself_ends_the_window_with_its_code() {
        let mut opened = opened("exit 3");
        let started = Timed::start();
        loop {
            if let Ok(told) = opened.told.recv_timeout(Duration::from_millis(100))
                && let Some(ended) = opened.window.hear(told).expect("it hears")
            {
                assert_eq!(ended, Ended::Went(Some(3)));
                break;
            }
            assert!(
                started.within(PATIENCE),
                "the window never ended with its cell: it {}",
                started.said(PATIENCE)
            );
        }
    }

    #[test]
    fn the_terminal_is_asked_for_what_the_cell_asks_of_its_own() {
        // The cell asks for kitty's keyboard with a key's release.
        let mut opened = opened("printf '\\033[>3u'; printf asked; sleep 30");
        opened.until("asked");
        opened.window.draw().expect("it draws");
        assert!(
            opened
                .window
                .asked
                .contains(KeyboardEnhancementFlags::REPORT_EVENT_TYPES),
            "the window's terminal wasn't asked for releases"
        );
        assert_eq!(opened.window.cell.standing, Standing::Moving);
    }

    #[test]
    fn a_cell_s_title_and_what_it_copies_reach_the_window_s_terminal() {
        let mut opened = opened("printf '\\033]0;its title\\007'; printf titled; sleep 30");
        opened.until("titled");
        let written = String::from_utf8_lossy(&opened.window.out).into_owned();
        assert!(
            written.contains("its title"),
            "the title never reached the terminal: {written:?}"
        );
    }
}
