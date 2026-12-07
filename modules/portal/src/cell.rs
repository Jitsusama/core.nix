//! A cell joined: the words that join it run on a pseudo-terminal of the
//! portal's own, and everything they draw is held on a screen here, never
//! passed straight to the window's terminal. Holding the screen is what
//! lets the portal own every square it shows: its one line under the
//! cell, something floating over it, and later what's folded or found.
//!
//! The screen is alacritty's terminal, and its thread reads the
//! pseudo-terminal; what the cell asks of its terminal (its title, a
//! colour, its size) comes back as events the window answers.

use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::term::{Config, Term, TermMode};
use alacritty_terminal::tty::{self, Options, Shell};
use alacritty_terminal::vte::ansi::{Color as Said, CursorShape, NamedColor, Rgb};
use crossterm::style::Color;

use crate::frame::{Caret, Frame, Held, Looks, Shape, Square, Style, Under};
use crate::pty::Patient;

/// The lines a cell's screen keeps once they've scrolled off its top.
const HISTORY: usize = 10_000;

/// The room a cell's screen has: its squares, and each square's size in
/// dots where the window's terminal says it, for a cell that asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
    pub square: (u16, u16),
}

impl Size {
    /// The size as the cell's program is told it.
    pub fn window(self) -> WindowSize {
        WindowSize {
            num_lines: self.rows,
            num_cols: self.columns,
            cell_width: self.square.0,
            cell_height: self.square.1,
        }
    }
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        usize::from(self.rows)
    }

    fn screen_lines(&self) -> usize {
        usize::from(self.rows)
    }

    fn columns(&self) -> usize {
        usize::from(self.columns)
    }
}

/// Hands each thing the cell's screen says to whoever joined it.
#[derive(Clone)]
pub struct Listener(Arc<dyn Fn(Event) + Send + Sync>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        (self.0)(event);
    }
}

pub struct Joined {
    screen: Arc<FairMutex<Term<Listener>>>,
    /// What the screen's thread hears: bytes for the cell, a new size,
    /// and the end.
    told: EventLoopSender,
    size: Size,
}

impl Joined {
    /// Joins a cell by running `words` on a pseudo-terminal of `size`,
    /// handing everything its screen says to `hear`.
    ///
    /// # Errors
    ///
    /// The pseudo-terminal couldn't be made, or the words couldn't be
    /// run, as when their program isn't on `PATH`.
    pub fn start(
        words: &[String],
        size: Size,
        hear: impl Fn(Event) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let (program, arguments) = words
            .split_first()
            .ok_or_else(|| io::Error::other("there are no words to join it by"))?;
        let listener = Listener(Arc::new(hear));
        let config = Config {
            scrolling_history: HISTORY,
            kitty_keyboard: true,
            ..Config::default()
        };
        let screen = Arc::new(FairMutex::new(Term::new(config, &size, listener.clone())));
        let options = Options {
            shell: Some(Shell::new(program.clone(), arguments.to_vec())),
            working_directory: None,
            drain_on_exit: true,
            // What the screen here answers to, whatever the window's own
            // terminal is: xterm's sequences. How many colours it takes
            // is the window's terminal's to say, since every colour the
            // cell draws is drawn there, so `COLORTERM` is left as the
            // portal was given it.
            env: HashMap::from([("TERM".to_owned(), "xterm-256color".to_owned())]),
        };
        let pty = Patient::new(tty::new(&options, size.window(), 0)?)?;
        let reading = EventLoop::new(Arc::clone(&screen), listener, pty, true, false)?;
        let told = reading.channel();
        // The thread is left to itself: it ends when it's told to, or
        // with the process.
        drop(reading.spawn());
        Ok(Self { screen, told, size })
    }

    /// Sends bytes to the cell, as its terminal would send what's typed.
    pub fn write(&self, bytes: Vec<u8>) {
        // A cell that has gone hears nothing, and its going is said by
        // its own event, so a send that fails says nothing more.
        let _ = self.told.send(Msg::Input(bytes.into()));
    }

    /// Gives the cell's screen another size, which its program is told
    /// as any terminal tells it.
    pub fn resize(&mut self, size: Size) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.screen.lock().resize(size);
        let _ = self.told.send(Msg::Resize(size.window()));
    }

    pub fn size(&self) -> Size {
        self.size
    }

    /// The modes the cell has its terminal in, which say how its keys
    /// are spelt.
    pub fn mode(&self) -> TermMode {
        *self.screen.lock().mode()
    }

    /// Moves what's shown through the lines scrolled off the top.
    pub fn scroll(&self, scroll: Scroll) {
        self.screen.lock().scroll_display(scroll);
    }

    /// How many lines back what's shown is scrolled.
    pub fn back(&self) -> usize {
        self.screen.lock().grid().display_offset()
    }

    /// Whether the cell's screen holds anything to read: a square with
    /// a letter in it, or one painted a colour of the cell's own. What
    /// a join writes before its session draws, a mode set or a
    /// question put to the terminal, leaves every square as it was.
    pub fn shows(&self) -> bool {
        let screen = self.screen.lock();
        let grid = screen.grid();
        let plain = Said::Named(NamedColor::Background);
        (0..grid.screen_lines())
            .filter_map(|row| i32::try_from(row).ok())
            .any(|row| {
                let squares = &grid[Line(row)];
                (0..grid.columns()).any(|column| {
                    let square = &squares[Column(column)];
                    !square.c.is_whitespace() || square.bg != plain
                })
            })
    }

    /// A colour the cell set for itself by its place in the palette.
    pub fn colour(&self, index: usize) -> Option<Rgb> {
        self.screen.lock().colors()[index]
    }

    /// The lines on the cell's screen at its newest, wherever it is
    /// scrolled to, each as it was written: a line the screen wrapped is
    /// read as one, by the screen's own mark of a wrap, for as many as
    /// `most` of its rows, so no line read here is without an end.
    pub fn lines(&self, most: usize) -> Vec<String> {
        let screen = self.screen.lock();
        let grid = screen.grid();
        let spacer = Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER;
        let mut lines: Vec<String> = Vec::new();
        // How many rows the last line holds, while the row before this
        // one wrapped into it.
        let mut wrapped: Option<usize> = None;
        for row in 0..grid.screen_lines() {
            let Ok(line) = i32::try_from(row) else { break };
            let squares = &grid[Line(line)];
            let mut text = String::new();
            let mut wraps = false;
            for column in 0..grid.columns() {
                let square = &squares[Column(column)];
                wraps = square.flags.contains(Flags::WRAPLINE);
                if !square.flags.intersects(spacer) {
                    text.push(square.c);
                    text.extend(square.zerowidth().into_iter().flatten());
                }
            }
            let rows = match (wrapped, lines.last_mut()) {
                (Some(rows), Some(last)) if rows < most => {
                    last.push_str(&text);
                    rows + 1
                }
                _ => {
                    lines.push(text);
                    1
                }
            };
            wrapped = wraps.then_some(rows);
        }
        lines
    }

    /// Draws the cell's screen on the frame's first rows, and says where
    /// its cursor stands, where it shows one.
    pub fn draw(&self, frame: &mut Frame) -> Option<Caret> {
        let screen = self.screen.lock();
        let content = screen.renderable_content();
        let back = i32::try_from(content.display_offset).unwrap_or(i32::MAX);
        let place = |line: i32, column: usize| {
            let row = u16::try_from(line.saturating_add(back)).ok()?;
            let column = u16::try_from(column).ok()?;
            (row < self.size.rows && column < self.size.columns).then_some((column, row))
        };
        for square in content.display_iter {
            if let Some((column, row)) = place(square.point.line.0, square.point.column.0) {
                frame.set(column, row, drawn(square.cell, content.colors));
            }
        }
        let shape = match content.cursor.shape {
            CursorShape::Hidden => return None,
            CursorShape::Block | CursorShape::HollowBlock => Shape::Block,
            CursorShape::Underline => Shape::Line,
            CursorShape::Beam => Shape::Bar,
        };
        let point = content.cursor.point;
        let (column, row) = place(point.line.0, point.column.0)?;
        Some(Caret {
            column,
            row,
            shape,
            blinks: screen.cursor_style().blinking,
        })
    }
}

impl Drop for Joined {
    /// Leaves the cell: its thread is told to end, and as it does it
    /// hangs up on the program that joined, as a closed terminal does.
    /// Nothing waits for that program to go: one that ignores a hang-up
    /// would hold the window's close for as long as it liked, with the
    /// terminal already given back. The cell itself is its holder's,
    /// and runs on.
    fn drop(&mut self) {
        let _ = self.told.send(Msg::Shutdown);
    }
}

/// One square of the cell's screen as the frame draws it.
fn drawn(cell: &Cell, colours: &Colors) -> Square {
    let flags = cell.flags;
    let held = if flags.contains(Flags::WIDE_CHAR_SPACER) {
        Held::Rest
    } else if flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
        || cell.c == ' '
        || cell.c.is_control()
    {
        Held::Blank
    } else {
        match cell.zerowidth() {
            Some(marks) if !marks.is_empty() => {
                let mut cluster = String::from(cell.c);
                cluster.extend(marks);
                Held::Cluster(cluster.into_boxed_str())
            }
            _ => Held::Char(cell.c),
        }
    };
    let mut looks = Looks::default();
    for (flag, look) in [
        (Flags::BOLD, Looks::BOLD),
        (Flags::DIM, Looks::DIM),
        (Flags::ITALIC, Looks::ITALIC),
        (Flags::INVERSE, Looks::INVERSE),
        (Flags::HIDDEN, Looks::HIDDEN),
        (Flags::STRIKEOUT, Looks::STRUCK),
    ] {
        if flags.contains(flag) {
            looks = looks.with(look);
        }
    }
    let (ink, faint) = colour(cell.fg, colours);
    if faint {
        looks = looks.with(Looks::DIM);
    }
    let under = if flags.contains(Flags::UNDERCURL) {
        Under::Curly
    } else if flags.contains(Flags::DOUBLE_UNDERLINE) {
        Under::Double
    } else if flags.contains(Flags::DOTTED_UNDERLINE) {
        Under::Dotted
    } else if flags.contains(Flags::DASHED_UNDERLINE) {
        Under::Dashed
    } else if flags.contains(Flags::UNDERLINE) {
        Under::Single
    } else {
        Under::None
    };
    Square {
        held,
        style: Style {
            ink,
            ground: colour(cell.bg, colours).0,
            looks,
            under,
            under_ink: cell.underline_color().map(|said| colour(said, colours).0),
        },
    }
}

/// A colour the cell named, as the window's terminal is asked for it,
/// and whether it's the faint one of its kind. One the cell named by its
/// place is left to the window's terminal, whose palette is the theme's,
/// unless the cell set that place a colour of its own.
fn colour(said: Said, colours: &Colors) -> (Color, bool) {
    let exact = |Rgb { r, g, b }| Color::Rgb { r, g, b };
    match said {
        Said::Spec(spec) => (exact(spec), false),
        Said::Indexed(index) => (
            colours[usize::from(index)].map_or(Color::AnsiValue(index), exact),
            false,
        ),
        Said::Named(name) => {
            if let Some(set) = colours[name as usize] {
                return (exact(set), false);
            }
            let place = name as usize;
            match name {
                NamedColor::DimForeground => (Color::Reset, true),
                _ if place < 16 => (Color::AnsiValue(place.to_le_bytes()[0]), false),
                _ if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize)
                    .contains(&place) =>
                {
                    let base = place - NamedColor::DimBlack as usize;
                    (Color::AnsiValue(base.to_le_bytes()[0]), true)
                }
                _ => (Color::Reset, false),
            }
        }
    }
}

/// Whether a process has gone, for the tests that watch a join end:
/// Linux alone lists a process where this looks for one.
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn gone(process: &str) -> bool {
    // A process the system no longer lists has gone as well.
    let state = std::fs::read_to_string(format!("/proc/{process}/stat")).unwrap_or_default();
    state
        .rsplit_once(") ")
        .is_none_or(|(_, rest)| rest.starts_with('Z'))
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use test_pace::Timed;

    use super::*;

    const SIZE: Size = Size {
        columns: 40,
        rows: 6,
        square: (0, 0),
    };

    /// How long an idle host may take over a shell's first words.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Joins a cell that is a shell running `script`, and waits until
    /// its screen shows `wanted` or it has gone.
    fn shown(script: &str, wanted: &str) -> (Joined, Frame, Option<Caret>) {
        let (tell, told) = mpsc::channel();
        let words = ["sh".to_owned(), "-c".to_owned(), script.to_owned()];
        let joined = Joined::start(&words, SIZE, move |event| {
            let _ = tell.send(event);
        })
        .expect("a shell joins");
        let started = Timed::start();
        loop {
            let mut frame = Frame::new(SIZE.columns, SIZE.rows);
            let caret = joined.draw(&mut frame);
            let found = (0..SIZE.rows).any(|row| frame.row_text(row).contains(wanted));
            if found || !started.within(PATIENCE) {
                return (joined, frame, caret);
            }
            let _ = told.recv_timeout(Duration::from_millis(200));
        }
    }

    #[test]
    fn what_the_cell_draws_is_held_on_the_portal_s_own_screen() {
        let (_joined, frame, _) = shown("printf 'one\\ntwo\\n'; sleep 30", "two");
        assert_eq!(frame.row_text(0), "one");
        assert_eq!(frame.row_text(1), "two");
    }

    /// Waits until `seen` holds of a cell, as long as an idle host
    /// may take at most.
    fn awaits(joined: &Joined, what: &str, seen: impl Fn(&Joined) -> bool) {
        let started = Timed::start();
        while !seen(joined) {
            assert!(
                started.within(PATIENCE),
                "{what}: it {}",
                started.said(PATIENCE)
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn a_screen_shows_something_once_any_square_holds_a_letter_or_a_colour_and_not_before() {
        // What a join writes before its session draws, here a mode
        // set, is heard and leaves every square as it was.
        let script = "stty -echo; printf '\\033[?2004h'; read -r go; \
                      printf '\\033[41m  \\033[m'; sleep 30";
        let (joined, _, _) = shown(script, "");
        awaits(&joined, "the cell never set its mode", |joined| {
            joined.mode().contains(TermMode::BRACKETED_PASTE)
        });
        assert!(
            !joined.shows(),
            "a screen nothing was drawn on shows something"
        );
        // Squares painted a colour of the cell's own hold no letter,
        // and are something to read all the same.
        joined.write(b"\n".to_vec());
        awaits(
            &joined,
            "squares painted a colour show nothing",
            Joined::shows,
        );
        // One letter on the last row is as much as one on the first.
        let (low, _, _) = shown("stty -echo; printf '\\033[6;1Hx'; sleep 30", "x");
        assert!(low.shows(), "a letter on the last row shows nothing");
    }

    #[test]
    fn the_cell_is_told_the_room_it_has() {
        let (_joined, frame, _) = shown("stty size; sleep 30", "6 40");
        assert_eq!(frame.row_text(0), "6 40");
    }

    #[test]
    fn a_new_size_reaches_the_cell() {
        let script = "trap 'stty size' WINCH; printf 'ready\\n'; while :; do sleep 1; done";
        let (mut joined, _, _) = shown(script, "ready");
        joined.resize(Size {
            columns: 30,
            rows: 4,
            square: (0, 0),
        });
        let started = Timed::start();
        loop {
            let mut frame = Frame::new(30, 4);
            joined.draw(&mut frame);
            let rows: Vec<String> = (0..4).map(|row| frame.row_text(row)).collect();
            if rows.iter().any(|row| row == "4 30") {
                assert_eq!(rows[0], "ready", "its screen lost what it showed");
                break;
            }
            assert!(
                started.within(PATIENCE),
                "the cell was never told its new size: {rows:?}: it {}",
                started.said(PATIENCE)
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn what_s_typed_reaches_the_cell() {
        let (joined, _, _) = shown("read word; echo got-$word; sleep 30", "");
        joined.write(b"this\r".to_vec());
        let started = Timed::start();
        loop {
            let mut frame = Frame::new(SIZE.columns, SIZE.rows);
            joined.draw(&mut frame);
            if (0..SIZE.rows).any(|row| frame.row_text(row) == "got-this") {
                break;
            }
            assert!(
                started.within(PATIENCE),
                "the cell never read what was typed: it {}",
                started.said(PATIENCE)
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn the_cell_s_colours_and_looks_are_kept() {
        let script = "printf '\\033[1;31mred\\033[0m \\033[38;2;1;2;3mrgb\\033[0m'; sleep 30";
        let (_joined, frame, _) = shown(script, "rgb");
        let red = frame.get(0, 0).style;
        assert_eq!(red.ink, Color::AnsiValue(1), "a colour named by its place");
        assert!(red.looks.has(Looks::BOLD), "bold was lost");
        assert_eq!(frame.get(4, 0).style.ink, Color::Rgb { r: 1, g: 2, b: 3 });
        assert_eq!(frame.get(3, 0).style, Style::default(), "the space between");
    }

    #[test]
    fn the_cursor_stands_where_the_cell_left_it() {
        let (_joined, _, caret) = shown("printf 'ab'; sleep 30", "ab");
        let caret = caret.expect("the cell shows its cursor");
        assert_eq!((caret.column, caret.row), (2, 0));
    }

    #[test]
    fn a_cell_that_goes_says_how_it_ended() {
        let (tell, told) = mpsc::channel();
        let words = ["sh".to_owned(), "-c".to_owned(), "exit 3".to_owned()];
        let _joined = Joined::start(&words, SIZE, move |event| {
            let _ = tell.send(event);
        })
        .expect("a shell joins");
        let started = Timed::start();
        loop {
            if let Ok(Event::ChildExit(status)) = told.recv_timeout(Duration::from_millis(200)) {
                assert_eq!(status.code(), Some(3));
                break;
            }
            assert!(
                started.within(PATIENCE),
                "the cell never said how it ended: it {}",
                started.said(PATIENCE)
            );
        }
    }

    // Linux alone lists a process where this looks for the join's.
    #[cfg(target_os = "linux")]
    #[test]
    fn what_a_join_said_last_is_kept_though_it_went_while_the_screen_was_in_use() {
        let folder = std::env::temp_dir().join(format!("portal-last-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the join to say its process in");
        let said = folder.join("pid");
        let script = format!(
            "echo $$ > {}; read -r go; printf 'last words'; exit 7",
            said.display()
        );
        let (tell, told) = mpsc::channel();
        let joined = Joined::start(
            &["sh".to_owned(), "-c".to_owned(), script],
            SIZE,
            move |event| {
                let _ = tell.send(event);
            },
        )
        .expect("a shell joins");
        let started = Timed::start();
        let waited = |what: &str| {
            assert!(
                started.within(PATIENCE),
                "{what}: it {}",
                started.said(PATIENCE)
            );
            std::thread::sleep(Duration::from_millis(10));
        };
        let process = loop {
            // The join hasn't written its process yet while this fails.
            let written = std::fs::read_to_string(&said).unwrap_or_default();
            if let Some(process) = written.strip_suffix('\n') {
                break process.to_owned();
            }
            waited("the join never said its process");
        };
        // The screen is held as the window holds it to draw, from before
        // the join says its last until after it has gone: its thread has
        // then read the words, can't draw them, and reads the hang-up.
        let screen = joined.screen.lock();
        joined.write(b"\n".to_vec());
        while !gone(&process) {
            waited("the join never went");
        }
        // Long enough for the thread to have read past the join's end.
        std::thread::sleep(Duration::from_millis(50));
        drop(screen);
        loop {
            let mut frame = Frame::new(SIZE.columns, SIZE.rows);
            joined.draw(&mut frame);
            if (0..SIZE.rows).any(|row| frame.row_text(row).contains("last words")) {
                break;
            }
            waited("the join's last words were lost as it hung up");
            let _ = told.recv_timeout(Duration::from_millis(50));
        }
        // The folder is scratch: one left behind costs nothing.
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn words_that_can_t_be_run_are_an_error() {
        let words = ["no-such-program-for-a-portal".to_owned()];
        assert!(
            Joined::start(&words, SIZE, |_| {}).is_err(),
            "a program that isn't there joined"
        );
    }
}
