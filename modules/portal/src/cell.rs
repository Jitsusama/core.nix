//! A cell joined: the words that join it run on a pseudo-terminal of the
//! portal's own, and everything they draw is held on a screen here, never
//! passed straight to the window's terminal. Holding the screen is what
//! lets the portal own every square it shows: its one line under the
//! cell, something floating over it, and later what's folded or found.
//! It is also what gives Normal its cursor: the screen keeps one of its
//! own for a terminal read as Vim reads a buffer, over its rows and all
//! that scrolled off them, and moves it as Vim's keys move one.
//!
//! The screen is alacritty's terminal, and its thread reads the
//! pseudo-terminal; what the cell asks of its terminal (its title, a
//! colour, its size) comes back as events the window answers.
//!
//! Long because what the screen does under Vim's keys is tested here
//! beside it, each case against a shell that draws on it.

use std::io;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Boundary, Column, Line, Point};
use alacritty_terminal::selection::Selection;
use alacritty_terminal::term::cell::{Cell, Flags, LineLength};
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::term::{Config, Term, TermMode};
use alacritty_terminal::tty::{self, Options, Shell};
use alacritty_terminal::vi_mode::ViMotion;
use alacritty_terminal::vte::ansi::{Color as Said, CursorShape, NamedColor, Rgb};
use crossterm::style::Color;

use crate::brackets;
use crate::folds::{self, Folds, Hidden, Row};
use crate::frame::{Caret, Frame, Held, Looks, Shape, Square, Style, Under};
use crate::jumps::{self, Jumps};
use crate::letters;
#[cfg(test)]
use crate::modes::Of;
use crate::modes::{Fold, Motion, Move, Object, Seek, Span, Taken};
use crate::outline::{self, Part};
use crate::pty::Patient;
use crate::seek::{Found, Place, Seeking};
use crate::select::{self, Picked};
use crate::view::{self, Bare};
use crate::watched::Watched;
use crate::words::{self, Word};

mod beneath;
mod jumped;
mod placed;
mod read;

/// The lines a cell's screen keeps once they've scrolled off its top.
/// A join told no other count keeps as many (`Joined::start`).
const HISTORY: usize = 10_000;

/// What a cell's join says of itself to the host of its session: the
/// variable `mycelium attach` reads a viewer's features from, and the
/// feature of a viewer that draws the session's own line itself
/// (line.rs), so its program needn't draw one above it.
const DRAWS_ITS_LINE: (&str, &str) = ("MYCELIUM_VIEWER_FEATURES", "status");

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

/// How what a search found is drawn: every match, and the one the
/// window's own cursor stands on.
#[derive(Clone, Copy, Debug)]
pub struct Lit {
    pub found: Style,
    pub current: Style,
    /// The ground under what's selected, each square keeping its own
    /// ink; where the theme names none, the square is turned about.
    pub selected: Color,
    /// The row a closed fold is said on.
    pub folded: Style,
}

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        (self.0)(event);
    }
}

pub struct Joined {
    screen: Watched<Listener>,
    /// What the screen's thread hears: bytes for the cell, a new size,
    /// and the end.
    told: EventLoopSender,
    size: Size,
    /// Whether a key has moved the window's own cursor since the keys
    /// became the window's: until one has, it goes where the cell's
    /// own goes.
    moved: AtomicBool,
    /// The column a run of j and k keeps going back to over lines too
    /// short to hold it, as Vim's cursor does: `NOWHERE` once any
    /// other key has moved the cursor.
    wanted: AtomicUsize,
    /// The lines half a screen is, once a count before Ctrl+D or
    /// Ctrl+U has said, as Vim's `scroll` keeps one: none until then,
    /// and none again once the cell has other rows.
    half: AtomicI32,
    /// The search of this screen: its pattern, and what's lit of it.
    seeking: Mutex<Seeking>,
    /// Where the window's own cursor and what's shown were last seen
    /// among the screen's lines, once a key has moved them.
    stood: Mutex<Option<Stood>>,
    /// What the rows round the cursor read where he stood, by which
    /// he's found on a talk drawn again with other lines above him.
    read: Mutex<Option<read::Read>>,
    /// What his line opened with as the window was last made
    /// another width, while he's still looked for by it.
    rewrapped: Mutex<Option<Rewrapped>>,
    /// The folds of this screen he has closed.
    folds: Mutex<Folds>,
    /// The rows of nothing a key of his left under the screen's last
    /// line.
    bare: Bare,
    /// What `g v` goes by.
    selected: Mutex<Selected>,
    /// The places the window's own cursor jumped from.
    jumps: Mutex<Jumps>,
    /// The lines the screen keeps once they've scrolled off its top:
    /// `HISTORY` for a cell, and what it was started with for a
    /// join that says its own, as a session's record does.
    keeps: usize,
    /// The ground of the boxes that head the screen's parts, where
    /// what is joined says one is its headings' alone, as a
    /// session's record says of what he typed: none for a cell,
    /// whose screen parts by its rows' grounds.
    heads: Option<Said>,
}

/// Where he stood as the window was made another width: there every
/// row is broken anew, by the screen at once and then by a session
/// that draws its talk again for the width, so no count of rows
/// finds his line and none reads as it did.
#[derive(Debug)]
struct Rewrapped {
    /// The letters his line opened with.
    opening: read::Opening,
    /// The row of the window his cursor was on.
    over: i32,
    /// How far down the cell's talk he was put by them last.
    found: Option<i64>,
    /// When the window was made that width. A session draws its
    /// talk again at once, and he's looked for only as long as one
    /// is given to (`REDRAWN`).
    at: Instant,
}

/// What `g v` goes by, as his editor's does by its last Visual area.
#[derive(Debug, Default)]
struct Selected {
    /// Whether the selection the screen holds is one he's making:
    /// what a copy leaves lit a moment is held there too, and is
    /// none to make again.
    live: bool,
    /// The last he made, as it ended, with the column a run of j and
    /// k kept then (`wanted`), which his editor keeps with its area
    /// and gives back with it.
    past: Option<(select::Past, usize)>,
}

/// Where the window's own cursor and what's shown stand among the
/// screen's lines. A cell that goes on talking takes its newest
/// screen out from under a cursor that's on it, and one that clears
/// what scrolled off and draws it all again, as a session does when
/// a line above what it shows has changed, leaves the screen showing
/// its newest with the cursor at the top: by this the lines he was
/// reading are found again.
#[derive(Clone, Copy, Debug)]
struct Stood {
    /// How many lines have scrolled off the top.
    off: usize,
    /// How many of those what's shown is back.
    back: usize,
    /// How many rows of nothing what's shown has under the screen's
    /// last line, which a cell that cleared its lines is shown
    /// without until it has drawn them again.
    bare: i32,
    /// The cursor's line, counted from the screen's first row.
    line: i32,
    /// Whether that's the screen's last line, on whichever of the
    /// rows the screen wrapped it across.
    last: bool,
    /// Whether the screen is the one a full-screen program takes in
    /// place of the cell's own, which keeps nothing that scrolls off.
    other: bool,
    /// When the cell was first seen to have cleared what scrolled
    /// off, while it hasn't drawn as many lines again.
    cleared: Option<Instant>,
    /// How far down such a cell's talk the cursor stands, once it
    /// has been put on his line among those drawn so far, which is
    /// done the once: a key of his goes from there, and no later
    /// look takes it back. Only the cell clearing again takes the
    /// cursor from there with no key of his, and it's put once more.
    found: Option<i64>,
    /// His line and how far back what's shown was as a cell that had
    /// filled all the screen keeps cleared it, where his rows are
    /// still looked for among those it draws again. A key pressed
    /// meanwhile went from where it found him, and they're looked
    /// for no more.
    sought: Option<(i32, usize)>,
    /// His line, how far back what's shown was and when the cell
    /// cleared its lines, where a talk drawn again had his rows
    /// nowhere near the line its top counts him to: they're looked
    /// for near that line, which is counted from the talk's end,
    /// at each look until the wait has run out. A key pressed
    /// meanwhile went from where the count put him, and they're
    /// looked for no more.
    ended: Option<(i32, usize, Instant)>,
}

impl Stood {
    fn on(screen: &Term<Listener>, bare: &Bare) -> Self {
        let line = screen.vi_mode_cursor.point.line;
        let wraps = |row: i32| {
            screen.grid()[Line(row)][screen.last_column()]
                .flags
                .contains(Flags::WRAPLINE)
        };
        // A cursor the screen left on no line it holds is read as on
        // the nearest that it does.
        let (top, bottom) = (screen.topmost_line(), screen.bottommost_line());
        Self {
            off: screen.history_size(),
            back: screen.grid().display_offset(),
            bare: bare.rows(),
            line: line.0,
            last: (line.clamp(top, bottom).0..bottom.0).all(wraps),
            other: screen.mode().contains(TermMode::ALT_SCREEN),
            cleared: None,
            found: None,
            sought: None,
            ended: None,
        }
    }

    /// How far down the cell's talk the cursor is, counted from the
    /// first line the screen keeps: what stays as lines are added
    /// under it, the screen taking the cursor up with its line.
    fn down(self) -> i64 {
        i64::try_from(self.off)
            .unwrap_or(i64::MAX)
            .saturating_add(i64::from(self.line))
    }

    /// Puts what's shown and the cursor on the lines they were on,
    /// on a screen that now has as many lines scrolled off as `off`:
    /// as far down the cell's talk as they were, counted from its
    /// top, since counted from its newest he'd be moved by every
    /// line the cell has added. The rows of nothing he left under
    /// its last line are counted on from the screen's own view, so
    /// the lines added fill them, the window on its first line
    /// still, as his editor's stays as a buffer grows under it.
    fn put(self, screen: &mut Term<Listener>, off: usize, keeps: usize) {
        let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
        // Once all the screen keeps has scrolled off, nothing here
        // counts the lines a cell draws under its newest, as one
        // drawing its talk again does: that's shown, the cursor on
        // the row it was on.
        let counted = self.back > 0 || off < keeps;
        let grown = if counted {
            count(off) - count(self.off)
        } else {
            0
        };
        // The cursor first: the screen keeps it in what's shown as
        // the view moves, and takes a selection's end to it. Uncounted
        // lines leave a selection's end where the screen took it, and
        // the cursor with it.
        if counted || screen.selection.is_none() {
            screen.vi_mode_cursor.point.line = Line(self.line - grown);
            seat(screen);
        }
        // The view is asked to move only where it has to: the screen
        // says so to the window each time, which looks again.
        let by = count(self.back) + grown - count(screen.grid().display_offset());
        if by != 0 {
            screen.scroll_display(Scroll::Delta(by));
        }
    }

    /// Puts the cursor on `line`, where his rows read as they did,
    /// and what's shown as far over it as it was, or as near that as
    /// the screen has lines for.
    fn put_on(self, screen: &mut Term<Listener>, line: i32) {
        let back = i32::try_from(self.back).unwrap_or(i32::MAX);
        shown_on(screen, line, self.line.saturating_add(back));
    }

    /// Where a search given up from here began: `lines` under the
    /// cursor, what's shown `back` lines further back. Whether that's
    /// the last line isn't known of lines a cell still owes, so he's
    /// held on it.
    fn began(self, (lines, back): (i32, i32)) -> Self {
        let view = i32::try_from(self.back)
            .unwrap_or(i32::MAX)
            .saturating_add(back);
        Self {
            line: self.line.saturating_add(lines),
            back: usize::try_from(view).unwrap_or(0),
            last: false,
            ..self
        }
    }

    /// Whether he follows what the cell adds: with the cursor on the
    /// last line of its newest, as his editor's Normal over a
    /// terminal follows it from the last line. A selection is of
    /// lines being read, and holds them.
    fn follows(&self, screen: &Term<Listener>) -> bool {
        self.back == 0 && self.last && screen.selection.is_none()
    }

    /// Keeps the cursor on the last row of the cell's newest. The
    /// screen takes it up with the line it was on; one it hasn't
    /// moved is left on its row, the last line's first where the
    /// screen wrapped that.
    fn follow(self, screen: &mut Term<Listener>) {
        if screen.vi_mode_cursor.point.line.0 != self.line {
            screen.vi_mode_cursor.point.line = screen.bottommost_line();
        }
    }
}

/// How long a cell that cleared what scrolled off is given to draw
/// the lines he was reading again. A session draws its talk again at
/// once; a cell that has begun anew may hold as many lines only much
/// later, and going back then would take him from its newest to
/// nothing he was reading.
const REDRAWN: Duration = Duration::from_secs(3);

impl Joined {
    /// Joins a cell by running `words` on a pseudo-terminal of `size`,
    /// handing everything its screen says to `hear`. The words alone
    /// are told that this viewer draws the session's line itself:
    /// it's said to nothing else the portal runs, and a shell would
    /// hand it on to every program under it.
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
        Self::joins(words, size, HISTORY, Some(DRAWS_ITS_LINE), hear)
    }

    /// Joins as `start` does, on a screen that keeps `keeps` lines
    /// once they've scrolled off its top: for what is read from its
    /// first line, as a session's record is, where a cell's screen
    /// is read at its newest. A line is held only once it has
    /// scrolled off, so a screen costs what it has kept and not
    /// what it may. Such a join is no viewer of a session, and says
    /// nothing of any line.
    ///
    /// # Errors
    ///
    /// As `start`.
    pub fn start_keeping(
        words: &[String],
        size: Size,
        keeps: usize,
        hear: impl Fn(Event) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        Self::joins(words, size, keeps, None, hear)
    }

    /// Joins by `words` on a screen that keeps `keeps` lines, the
    /// words run with `says` in their environment where there is one.
    fn joins(
        words: &[String],
        size: Size,
        keeps: usize,
        says: Option<(&str, &str)>,
        hear: impl Fn(Event) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let (program, arguments) = words
            .split_first()
            .ok_or_else(|| io::Error::other("there are no words to join it by"))?;
        let listener = Listener(Arc::new(hear));
        let config = Config {
            scrolling_history: keeps,
            kitty_keyboard: true,
            ..Config::default()
        };
        let screen = Watched::new(Term::new(config, &size, listener.clone()));
        let options = Options {
            shell: Some(Shell::new(program.clone(), arguments.to_vec())),
            working_directory: None,
            drain_on_exit: true,
            // What the screen here answers to, whatever the window's own
            // terminal is: xterm's sequences. How many colours it takes
            // is the window's terminal's to say, since every colour the
            // cell draws is drawn there, so `COLORTERM` is left as the
            // portal was given it.
            env: [("TERM", "xterm-256color")]
                .into_iter()
                .chain(says)
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
        };
        let pty = Patient::new(tty::new(&options, size.window(), 0)?)?;
        let reading = EventLoop::new(screen.written(), listener, pty, true, false)?;
        let told = reading.channel();
        // The thread is left to itself: it ends when it's told to, or
        // with the process.
        drop(reading.spawn());
        Ok(Self {
            screen,
            told,
            size,
            moved: AtomicBool::new(false),
            wanted: AtomicUsize::new(NOWHERE),
            half: AtomicI32::new(0),
            seeking: Mutex::new(Seeking::default()),
            stood: Mutex::new(None),
            read: Mutex::new(None),
            rewrapped: Mutex::new(None),
            folds: Mutex::new(Folds::default()),
            bare: Bare::default(),
            selected: Mutex::new(Selected::default()),
            jumps: Mutex::new(Jumps::default()),
            keeps,
            heads: None,
        })
    }

    /// Says the ground of the boxes that head the screen's parts,
    /// which the list of its parts and the keys that go from part
    /// to part then go by (src/outline/heads.rs).
    pub fn heads(&mut self, ground: Said) {
        self.heads = Some(ground);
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
        if size.rows != self.size.rows {
            self.half.store(0, Ordering::Relaxed);
        }
        let width = size.columns != self.size.columns;
        self.size = size;
        self.rewraps(size, width);
        // And no row reads as it did, so none is found again by it.
        self.selected().past = None;
        // Lines wrap anew at another width, and the screen itself
        // keeps the view by them: where he stood is read afresh, on
        // a window that's filled.
        *self.stood() = None;
        self.bare.set(0);

        let _ = self.told.send(Msg::Resize(size.window()));
    }

    /// Gives the screen its new size, and at another width keeps
    /// what the line he's on opens with, for the next look to find
    /// him by (`finds_rewrapped`). Following the cell he's on its
    /// newest whatever it does, and a search being typed begins
    /// where he is.
    fn rewraps(&self, size: Size, width: bool) {
        let mut screen = self.screen.lock();
        let his = screen.mode().contains(TermMode::VI) && self.moved.load(Ordering::Relaxed);
        let on = Stood::on(&screen, &self.bare);
        let now = Instant::now();
        // A window made another size again while he's looked for is
        // looked for still by what he was on first: a window dragged
        // is made many, each before the cell has drawn for the last,
        // and the cursor is on nothing of his meanwhile.
        let lasts = |was: &Rewrapped| now.saturating_duration_since(was.at) < REDRAWN;
        let sought = self.rewrapped().take().filter(lasts);
        let taken = || {
            let back = i32::try_from(on.back).unwrap_or(i32::MAX);
            let over = on.line.saturating_add(back);
            let reads = width && !on.other && !on.follows(&screen);
            let opening = reads.then(|| read::opening(&screen)).flatten();
            opening.map(|opening| (opening, over))
        };
        let kept = (his && !self.seeking().typed())
            .then(|| sought.map(|was| (was.opening, was.over)).or_else(taken))
            .flatten();
        screen.resize(size);
        *self.rewrapped() = kept.map(|(opening, over)| Rewrapped {
            opening,
            // A window made shorter too has no such row: its last.
            over: over.min(i32::from(size.rows) - 1),
            found: None,
            at: now,
        });
    }

    pub fn size(&self) -> Size {
        self.size
    }

    /// The modes the cell has its terminal in, which say how its keys
    /// are spelt. That the window stands on the screen is no mode of
    /// the cell's, so it's left out.
    pub fn mode(&self) -> TermMode {
        self.screen.lock().mode().difference(TermMode::VI)
    }

    /// Gives the screen a cursor of the window's own while the keys
    /// are the window's, where the cell's own cursor stands, or at the
    /// top of what's shown where that one is scrolled out of sight;
    /// and takes it away as the keys go back to the cell. Asked again
    /// while it has it, it brings the cursor to where the cell's own
    /// now stands until a key has moved it: a cell opened with the
    /// keys the window's has drawn nothing yet, and its cursor comes
    /// to rest only as it draws.
    pub fn stand(&self, on: bool) {
        let mut screen = self.screen.lock();
        if screen.mode().contains(TermMode::VI) != on {
            screen.toggle_vi_mode();
            self.moved.store(false, Ordering::Relaxed);
            self.wanted.store(NOWHERE, Ordering::Relaxed);
            // A selection is made with this cursor and goes with it,
            // and so do the rows of nothing it left under the screen's
            // last line: the cell's keys are typed at its newest.
            self.keeps(&screen);
            screen.selection = None;
            self.bare.set(0);
        }
        if on && !self.moved.load(Ordering::Relaxed) {
            screen.vi_mode_cursor.point = screen.grid().cursor.point;
        }
    }

    /// Moves the window's own cursor `times` over, as Vim's key for
    /// the motion moves one, the view following it; it stops at an end
    /// of what the screen holds, however many were asked, but by
    /// paragraphs, where Vim's stays put asked more than there are
    /// (`paragraph`). Nothing that
    /// shows moves while the keys are the cell's, since the screen has
    /// this cursor only while they're the window's.
    pub fn go(&self, motion: Motion, times: u32) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        self.moved.store(true, Ordering::Relaxed);
        // A count before a line's end is of lines, the end gone to
        // being that of the last of them (`by_lines`): where none is
        // under the cursor to go to it stays where it is, and j and
        // k go to each line's end after it all the same, as Vim's.
        // Its `+`, `-` and `_` go by lines the same way, to the
        // first letter of the one they end on, `_` one fewer than
        // it's asked; where none is that way they do nothing.
        let by = match motion {
            Motion::LineEnd | Motion::FirstHere => Some((false, times.saturating_sub(1))),
            Motion::FirstBelow => Some((false, times)),
            Motion::FirstAbove => Some((true, times)),
            _ => None,
        };
        let lines = by.is_some() && motion != Motion::LineEnd;
        let firsts = lines || motion == Motion::Column;
        if by.is_some_and(|(back, lines)| !self.by_lines(&mut screen, back, lines)) {
            if !firsts {
                self.wanted.store(LINE_END, Ordering::Relaxed);
            }
            return self.left(&mut screen, owed);
        }
        // A line has one start and one end, however many are asked,
        // and a count before a letter of it says which, gone to at once.
        let (times, which) = match motion {
            _ if by.is_some() || motion == Motion::LineStart => (1, 1),
            Motion::Letter(_) | Motion::Column => (1, times),
            _ => (times, 1),
        };
        // Up or down a line the cursor goes back to the column a run
        // of the two began in, wherever a shorter line left it, and
        // to each line's end once a key has taken it to one.
        let upright = matches!(motion, Motion::Up | Motion::Down);
        let wanted = match self.wanted.load(Ordering::Relaxed) {
            _ if motion == Motion::LineEnd => LINE_END,
            _ if !upright => NOWHERE,
            NOWHERE => screen.vi_mode_cursor.point.column.0,
            wanted => wanted,
        };
        let back = screen.grid().display_offset();
        // Along its line the cursor goes into a closed fold, which
        // opens it, as Vim's does; a paragraph on or back goes over
        // the one it's on, and opens the one it ends in. To a line's
        // first letter from another line it opens none, as up or down,
        // and none to a column of its line by `|`, as Vim's opens none.
        let blocks = matches!(motion, Motion::ParagraphOn | Motion::ParagraphBack);
        if !upright && !blocks && !firsts {
            self.opens_over(&screen);
        }
        // By paragraphs, and to a bracket's other, it's a jump.
        let jumps = blocks || motion == Motion::Match;
        let from = jumps.then(|| jumps::place(&screen));
        // The screen's parts are read once for however many lines are
        // asked, since reading them is reading every line it keeps.
        let breaks = self.breaks(&screen);
        let folded = (upright || blocks) && self.folds().any();
        let parts = folded.then(|| outline::spans(&screen));
        let began = screen.vi_mode_cursor.point;
        for nth in 0..times {
            let was = screen.vi_mode_cursor.point;
            // A closed fold is one line to go up or down from.
            let closed = parts.as_deref();
            let over = closed.and_then(|parts| self.closed_over(&screen, parts));
            if let Some((first, last)) = over {
                let up = matches!(motion, Motion::Up | Motion::ParagraphBack);
                screen.vi_mode_cursor.point.line = if up { first } else { last };
            }
            if !blocks {
                step(&mut screen, motion, which, breaks);
            } else if !paragraph(&mut screen, motion, nth + 1 == times) {
                screen.vi_mode_cursor.point = began;
                break;
            }
            if screen.vi_mode_cursor.point == was {
                break;
            }
        }
        // Onto a closed fold from under it the cursor is on its
        // first line, as from over it and as Vim's is: where a key
        // along the line goes into it from, and which box of a run
        // that opens. One that went no further down stays on the
        // last line, where the cell is followed from.
        let closed = parts.as_deref().filter(|_| motion == Motion::Up);
        if let Some((first, _)) = closed.and_then(|parts| self.closed_over(&screen, parts)) {
            screen.vi_mode_cursor.point.line = first;
        }
        // An h or l that went nowhere leaves the column wanted as it
        // was, as Vim's does.
        let aside = matches!(motion, Motion::Left | Motion::Right);
        if !aside || screen.vi_mode_cursor.point != began {
            self.wanted.store(wanted, Ordering::Relaxed);
        }
        // After `|` they keep to the column it was asked for, however
        // short its own line was, as Vim's do.
        if motion == Motion::Column {
            let kept = kept_after_column(&screen, which);
            self.wanted.store(kept, Ordering::Relaxed);
        }
        if upright {
            // One that went nowhere stays as it was, where a count
            // before `$` left it short of the end it wants.
            if wanted != LINE_END || screen.vi_mode_cursor.point != began {
                settle(&mut screen, wanted, breaks);
            }
        } else if !firsts {
            // A word's start or end may be in the next fold down.
            self.opens_over(&screen);
        }
        // The screen's own motions bring the view after each step, and
        // a word or a line's end found here may be on a row it doesn't
        // show: his editor's window looks once, at where they ended.
        let hidden = self.hidden(&screen);
        view::bring_from(&mut screen, &hidden, &self.bare, back);
        select::follow(&mut screen);
        if let Some(from) = from.filter(|_| screen.vi_mode_cursor.point != began) {
            self.jumped(&screen, from);
        }
        self.left(&mut screen, owed);
    }

    /// Puts the window's own cursor on a square of the window, as a
    /// click puts his editor's: on the line that row shows, at that
    /// column or at the line's last letter where the line is shorter;
    /// on a closed fold at its first line's start; and under the last
    /// row shown, on that row's line. The view follows as it follows
    /// a key, so a square near an edge brings the lines beyond it. A
    /// selection isn't taken along: the modes end one at a click.
    pub fn point(&self, column: u16, row: u16) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        let rows = self.rows(&screen);
        let (line, column) = match rows.get(usize::from(row)).or(rows.last()) {
            Some(Row::Line(line)) => (*line, usize::from(column)),
            Some(Row::Closed { from, .. }) => (*from, 0),
            None => return,
        };
        self.moved.store(true, Ordering::Relaxed);
        self.wanted.store(NOWHERE, Ordering::Relaxed);
        let back = screen.grid().display_offset();
        screen.vi_mode_cursor.point.line = Line(line);
        settle(&mut screen, column, false);
        let hidden = self.hidden(&screen);
        view::bring_from(&mut screen, &hidden, &self.bare, back);
        self.left(&mut screen, owed);
    }

    /// Takes the window's own cursor `lines` lines down, or up when
    /// `back`, as a count before Vim's `$` does on its way to the
    /// last one's end, and as its `+` and `-` do: by whole lines,
    /// however many rows the screen wrapped one over, a closed fold
    /// being one line, and to the screen's last line that way where
    /// fewer are. False, the cursor where it was, where one is
    /// asked and none is that way.
    fn by_lines(&self, screen: &mut Term<Listener>, back: bool, lines: u32) -> bool {
        let parts = (lines > 0 && self.folds().any()).then(|| outline::spans(screen));
        let closed = parts.as_deref();
        let mut went = lines == 0;
        for _ in 0..lines {
            let over = closed.and_then(|parts| self.closed_over(screen, parts));
            let line = screen.vi_mode_cursor.point.line;
            let (first, last) = over.unwrap_or((line, line));
            let (first, last) = (words::rows(screen, first).0, words::rows(screen, last).1);
            let (edge, next) = if back {
                (first <= screen.topmost_line(), first - 1)
            } else {
                (last >= screen.bottommost_line(), last + 1)
            };
            if edge {
                break;
            }
            screen.vi_mode_cursor.point.line = next;
            went = true;
        }
        // Up onto a closed fold the cursor is on its first line, as
        // down onto one.
        let onto = closed.filter(|_| went && back);
        if let Some((first, _)) = onto.and_then(|parts| self.closed_over(screen, parts)) {
            screen.vi_mode_cursor.point.line = first;
        }
        went
    }

    /// The folds he has closed, whatever became of the last to hold
    /// them.
    fn folds(&self) -> MutexGuard<'_, Folds> {
        self.folds.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Closes or opens the fold the window's own cursor is in, or
    /// every fold, as Vim's keys for a page's folds do, and says
    /// whether there was a fold to: what a session answered is none.
    /// The cursor stays on its line as Vim's does, which a fold
    /// closed over it shows as the fold's row and one opened shows
    /// again: a run opened from a box he closed in it leaves him
    /// on that box, closed still.
    pub fn fold(&self, fold: Fold) -> bool {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        let parts = outline::spans(&screen);
        let took = self.folds().take(fold, &parts, outline::stands(&screen));
        // Rows a fold hid are shown again over the cursor's, or drawn
        // up from under it, and the view goes after it as his
        // editor's does once its folds change: not after a cursor
        // that's the cell's still, which the view isn't his to move
        // from.
        if self.moved.load(Ordering::Relaxed) {
            let hidden = self.hidden(&screen);
            view::bring(&mut screen, &hidden, &self.bare);
        }
        self.left(&mut screen, owed);
        took
    }

    /// The first line and the last of the closed fold the window's
    /// own cursor is in, of the screen's parts, as the screen counts
    /// its lines.
    fn closed_over(&self, screen: &Term<Listener>, parts: &[Part]) -> Option<(Line, Line)> {
        let part = folds::over(parts, &self.folds(), outline::stands(screen))?;
        let line = |down: usize| Line(screen.topmost_line().0 + i32::try_from(down).unwrap_or(0));
        Some((line(part.down), line(part.down + part.rows - 1)))
    }

    /// Opens the closed fold the window's own cursor is in, as Vim
    /// opens one a search or a move along its line has gone into.
    fn opens_over(&self, screen: &Term<Listener>) {
        let mut folds = self.folds();
        if !folds.any() {
            return;
        }
        folds.open(&outline::spans(screen), outline::stands(screen));
    }

    /// The lines the closed folds hide while the keys are the
    /// window's, by which the view's rows are counted as it shows
    /// them: none while no fold is closed.
    fn hidden(&self, screen: &Term<Listener>) -> Hidden {
        let folds = self.folds();
        if !folds.any() || !screen.mode().contains(TermMode::VI) {
            return Hidden::default();
        }
        folds.hides(&outline::spans(screen))
    }

    /// Brings the view after a cursor the search or the outline took
    /// somewhere, from where it showed `back` lines from the newest
    /// before that and by the rows shown: those two bring it by the
    /// screen's own lines, which moves it for a line the window
    /// shows already on a row drawn up from under a closed fold, and
    /// fills a window that a key of his left past the end.
    fn settles(&self, screen: &mut Term<Listener>, back: usize) {
        if self.folds().any() || self.bare.rows() > 0 {
            let hidden = self.hidden(screen);
            view::bring_from(screen, &hidden, &self.bare, back);
        }
    }

    /// The rows the window shows of the screen: its lines from the
    /// first in view, each closed fold a row of its own while the
    /// keys are the window's, and from as many lines over that as
    /// fill the window where closed folds leave the screen's own
    /// rows too few. Past the screen's last line it shows none: the
    /// rows of nothing a key of his left under it. A cell that has
    /// the keys is shown the screen as it drew it, since its own
    /// cursor is on it.
    fn rows(&self, screen: &Term<Listener>) -> Vec<Row> {
        let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
        let rows = usize::from(self.size.rows).min(screen.screen_lines());
        let window = folds::Window {
            kept: screen.topmost_line().0,
            first: -back,
            last: screen.bottommost_line().0,
            rows,
        };
        let folds = self.folds();
        if folds.any() && screen.mode().contains(TermMode::VI) {
            let parts = outline::spans(screen);
            let first = view::first(screen, &folds.hides(&parts), &self.bare);
            let first = window.kept + first - 1;
            return folds::shown(&parts, &folds, folds::Window { first, ..window });
        }
        let first = window.first + self.bare.rows();
        (first..=window.last).take(rows).map(Row::Line).collect()
    }

    /// Where he was last seen to stand.
    fn stood(&self) -> MutexGuard<'_, Option<Stood>> {
        self.stood.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What the rows round the cursor read where he stood.
    fn read(&self) -> MutexGuard<'_, Option<read::Read>> {
        self.read.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What he's looked for by in a window made another width.
    fn rewrapped(&self) -> MutexGuard<'_, Option<Rewrapped>> {
        self.rewrapped
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Where a look leaves him in a window made another width a
    /// moment ago, or nothing once he's looked for no more and it
    /// leaves him as any other look would. The screen breaks every
    /// row anew and leaves its own cursor on whatever row is there,
    /// and a session then draws its talk again for the width, the
    /// cursor on nothing of his until the letters his line opened
    /// with are drawn: he's put on the row that reads them, on the
    /// row of the window he was on, and until then the cell's newest
    /// is shown as the cell leaves it. Without this a window made
    /// narrower or wider over a session left him on its newest, or
    /// as many rows off his line as the talk had other rows above it.
    fn finds_rewrapped(&self, screen: &mut Term<Listener>, now: Instant) -> Option<Stood> {
        let his = screen.mode().contains(TermMode::VI) && self.moved.load(Ordering::Relaxed);
        let mut rewrapped = self.rewrapped();
        let lasts = |was: &&mut Rewrapped| his && now.saturating_duration_since(was.at) < REDRAWN;
        let Some(was) = rewrapped.as_mut().filter(lasts) else {
            *rewrapped = None;
            return None;
        };
        let on = Stood::on(screen, &self.bare);
        // A look that finds him where the last put him, on a row
        // that reads the letters still, reads no more of the talk
        // for them: it's as long as all the screen keeps.
        let here = was.found == Some(on.down()) && read::opens_from(screen, &was.opening);
        let whole = screen.history_size() < self.keeps;
        let found = here.then_some(on.line);
        let Some(line) = found.or_else(|| read::opens(screen, &was.opening, whole)) else {
            was.found = None;
            return Some(Stood {
                cleared: Some(was.at),
                ..on
            });
        };
        shown_on(screen, line, was.over);
        let put = Stood::on(screen, &self.bare);
        was.found = Some(put.down());
        *self.read() = read::taken(screen);
        // He wasn't following the cell, and a talk half drawn that
        // ends on his line for now doesn't have him follow it.
        Some(Stood { last: false, ..put })
    }

    /// Puts him on the rows that read as his did, where the count
    /// of a talk drawn again has put him on others: asked the once,
    /// as the count puts him. A selection's end and a search being
    /// typed are left to the count, which they're counted by too.
    /// Whether they were found.
    fn finds(&self, screen: &mut Term<Listener>, was: Stood) -> bool {
        let put = screen.vi_mode_cursor.point.line.0;
        self.finds_near(screen, was, put)
    }

    /// Looks once more for the rows a talk drawn again had nowhere
    /// near the line its top counts him to, near the line he was on
    /// counted from its end, and says where that leaves him: on
    /// them, or as he `was` with them still sought or the wait run
    /// out. Lines added above what he reads leave it as far from the
    /// talk's end as it was, which no count from its top finds: a
    /// session's record gains all the talk before the part he was
    /// shown at once, and he was left that many rows up, on other
    /// words (Joel, 2026-12-12: "start with newest first at the
    /// bottom of the page and then newer records should go to the
    /// top offscreen where you can scroll up to, like a normal
    /// terminal window"). The talk's end isn't there until it's all
    /// drawn, so they're looked for at each look.
    fn finds_from_end(
        &self,
        screen: &mut Term<Listener>,
        was: Stood,
        seen: Stood,
        now: Instant,
    ) -> Result<Stood, Stood> {
        let waited = |cleared| now.saturating_duration_since(cleared) < REDRAWN;
        let Some((line, back, _)) = was.ended.filter(|ended| !seen.other && waited(ended.2)) else {
            return Err(Stood { ended: None, ..was });
        };
        if self.finds_near(screen, Stood { back, line, ..seen }, line) {
            return Ok(Stood::on(screen, &self.bare));
        }
        Err(was)
    }

    /// Puts him on the rows that read as his did and are nearest
    /// the line `near`, which is where the count would have him: a
    /// line the screen may not hold, where the talk was drawn again
    /// too short to reach it. Whether they were found.
    fn finds_near(&self, screen: &mut Term<Listener>, was: Stood, near: i32) -> bool {
        if screen.selection.is_some() || self.seeking().typed() {
            return false;
        }
        let found = self
            .read()
            .as_ref()
            .and_then(|read| read::found(screen, read, near));
        let put = screen.vi_mode_cursor.point.line.0;
        if let Some(line) = found.filter(|line| *line != put) {
            was.put_on(screen, line);
        }
        found.is_some()
    }

    /// What `g v` goes by.
    fn selected(&self) -> MutexGuard<'_, Selected> {
        self.selected.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the selection he was making for `g v` to make again, as
    /// it ends: asked before anything ends one or lights another.
    /// One the screen holds no more leaves the last kept as it was.
    /// The column a run of j and k kept ends with it, as Vim's does
    /// at Escape. Whether he was making one.
    fn keeps(&self, screen: &Term<Listener>) -> bool {
        let mut selected = self.selected();
        let live = std::mem::take(&mut selected.live);
        if live {
            let wanted = self.wanted.swap(NOWHERE, Ordering::Relaxed);
            let ended = select::past(screen).map(|past| (past, wanted));
            selected.past = ended.or(selected.past.take());
        }
        live
    }

    /// Whether he's making a selection, so that the window's own
    /// cursor may stand on a line's break, the square past its last
    /// letter, as Vim's Visual cursor may and its Normal one never
    /// does.
    fn breaks(&self, screen: &Term<Listener>) -> bool {
        self.selected().live && screen.selection.is_some()
    }

    /// Keeps what's shown and the window's own cursor on the lines a
    /// key of his left them on, whatever the cell has drawn since:
    /// asked whenever the screen may have changed. The screen itself
    /// holds a view that's back still as lines scroll off, and one
    /// on its newest that a key of his left to it (`watched`). One
    /// that wasn't, nothing having scrolled off yet to leave it back
    /// by or no key pressed since the cell drew its lines again, is
    /// held here: what's shown goes as many lines back as the cell
    /// has added. Held either way, it then goes on by as few lines
    /// as put the margin under his cursor, as his editor's window
    /// does when lines are added under its own. A view found nearer
    /// the newest than it was left says the cell cleared what
    /// scrolled off, and it's put back once the lines above it are
    /// there again.
    pub fn keep(&self, now: Instant) {
        self.looks(&mut self.screen.lock(), now);
    }

    /// Takes where a key of his has left him for where he stands,
    /// unless a cell that cleared the lines he was on still owes
    /// them: the key moved over what the cell has drawn so far, and
    /// he's put back on his lines all the same once they're there.
    fn left(&self, screen: &mut Term<Listener>, owed: bool) {
        // A key pressed where he's kept went from there: he's looked
        // for no more by what he was on at another width.
        if !owed {
            *self.rewrapped() = None;
        }
        // A search being typed counts its view from the grid's own,
        // which is left as its keys leave it until it ends.
        if self.moved.load(Ordering::Relaxed) && !self.seeking().typed() {
            let follows = Stood::on(screen, &self.bare).last && screen.selection.is_none();
            let hidden = self.hidden(screen);
            view::rests(screen, &hidden, &self.bare, follows);
        }
        let on = Stood::on(screen, &self.bare);
        let mut stood = self.stood();
        // What his rows read is kept with where he stands: of the
        // lines a cell still owes him it's what they read before,
        // and of a search being typed what they read where it began,
        // which is where he stands again if it's given up.
        let held = stood.is_some_and(|was| owed && was.off < self.keeps);
        if !held && !self.seeking().typed() {
            *self.read() = read::taken(screen);
        }
        *stood = Some(match *stood {
            // Past what the screen keeps no lines are owed that he
            // could be put back on: the key left him where he is,
            // and the wait for the cell's talk goes on.
            Some(was) if owed && was.off >= self.keeps => Stood {
                off: was.off,
                cleared: was.cleared,
                ..on
            },
            // A key pressed once he's been put on his line went
            // from there, and it's where the key left him that the
            // cursor is then known to stand.
            Some(was) if owed => Stood {
                found: was.found.map(|_| on.down()),
                ..was
            },
            _ => on,
        });
        drop(stood);
        self.screen.ward(self.kept(screen));
    }

    /// Whether a view of the screen's newest is one he's to be kept
    /// on once this look at it ends: where he stands on lines he
    /// doesn't follow the cell from. Lines a cell cleared and still
    /// owes are counted from the first it draws again, which a view
    /// left back among them would miscount.
    fn kept(&self, screen: &Term<Listener>) -> bool {
        let stood = *self.stood();
        stood.is_some_and(|stood| {
            let follows = stood.follows(screen) && !self.seeking().typed();
            stood.cleared.is_none() && !follows
        })
    }

    /// Lets the screen's newest go with the cell again where he's no
    /// longer kept on it. A key of his says that he is, and a look
    /// that took the view on after lines added under it: a look of
    /// the window's own that found a talk half drawn again and said
    /// so would have the rest of it counted as lines added.
    fn lets_go(&self, screen: &Term<Listener>) {
        if !self.kept(screen) {
            self.screen.ward(false);
        }
    }

    /// Puts him back where he stood if the cell has added lines under
    /// a view of its newest, or cleared the lines and drawn them
    /// again, and says whether it still owes them.
    fn hold(&self, screen: &mut Term<Listener>, now: Instant) -> bool {
        let owed = self.puts_back(screen, now, false);
        self.lets_go(screen);
        owed
    }

    /// Holds him as `hold` does, for a look that shows the screen
    /// and takes no key of his: his editor's window looks at where
    /// it shows from as it draws, so a view held over lines added
    /// under his cursor goes on here as far as that window would. A
    /// key's own look leaves that to the key, which is pressed at
    /// the rows he was last shown, as a click is.
    fn looks(&self, screen: &mut Term<Listener>, now: Instant) {
        self.puts_back(screen, now, true);
        self.lets_go(screen);
    }

    /// Where a look leaves him in a cell that had filled all the
    /// screen keeps and `cleared` it, and whether his lines are
    /// still owed. No count finds them: the first line kept isn't
    /// the first of its talk, before or after. Nor does any say
    /// when a talk that long is whole again: the screen is full
    /// well before its end, and lines still being drawn would be
    /// counted as added under a view held on them. He's left as
    /// near its newest as the last key left him, the cursor on its
    /// row, until the wait has run out: a view that was back, on
    /// the newest. What his rows read finds them all the same, once
    /// the cell has drawn them: a talk drawn again ends where it
    /// did, or near it, so they're looked for from the line he was
    /// on, which is counted from the talk's end. Found, they're
    /// where he stands, and what the cell draws after them is added
    /// under lines he reads. Without this a long session that drew
    /// its talk again took a view that was back to its newest, and
    /// left the cursor as many rows off his line as the talk was
    /// drawn shorter or longer by.
    fn past_kept(
        &self,
        screen: &mut Term<Listener>,
        was: Stood,
        seen: Stood,
        cleared: Instant,
    ) -> (Stood, bool) {
        let first = was.cleared.is_none();
        let at = if first && was.back > 0 {
            Stood {
                off: was.off,
                ..seen
            }
        } else {
            was
        };
        let sought = if first {
            Some((was.line, was.back))
        } else {
            was.sought
        };
        at.put(screen, at.off, self.keeps);
        // Found, they're shown on the row of the window they were
        // on.
        let his = |(line, back)| self.finds_near(screen, Stood { back, line, ..at }, line);
        if sought.is_some_and(his) {
            return (Stood::on(screen, &self.bare), false);
        }
        let waits = Stood {
            cleared: Some(cleared),
            sought,
            ..at
        };
        (waits, true)
    }

    /// What `hold` does to the screen, before it's said how the
    /// screen is to be left: `shows` says whether the look is one
    /// of `looks`, that shows the screen.
    fn puts_back(&self, screen: &mut Term<Listener>, now: Instant, shows: bool) -> bool {
        let his = screen.mode().contains(TermMode::VI) && self.moved.load(Ordering::Relaxed);
        let mut stood = self.stood();
        // A screen taken in place of the cell's own, or given back,
        // holds none of the lines he left rows of nothing under, and
        // none are left under it again by where he stood.
        let other = screen.mode().contains(TermMode::ALT_SCREEN);
        if stood.is_some_and(|was| was.other != other) {
            self.bare.set(0);
            *stood = stood.map(|was| Stood { bare: 0, ..was });
        }
        if let Some(left) = self.finds_rewrapped(screen, now) {
            *stood = Some(left);
            return left.cleared.is_some();
        }
        let seen = Stood::on(screen, &self.bare);
        let emptied = self.screen.found_cleared();
        // Where he stood isn't known of a window made another size,
        // whose lines wrap anew: a search being typed is counted in
        // lines as they wrapped before, and begins where he is.
        let Some(was) = stood.filter(|_| his) else {
            *stood = his.then_some(seen);
            *self.read() = his.then(|| read::taken(screen)).flatten();
            self.seeking().loses();
            return false;
        };
        // A cell that cleared what scrolled off has none of the lines
        // he left rows of nothing under: it's shown from its first
        // row, and they're left again once it has drawn those lines.
        if seen.off < was.off {
            self.bare.set(0);
        }
        let was = match self.finds_from_end(screen, was, seen, now) {
            Ok(found) => {
                *stood = Some(found);
                return false;
            }
            Err(was) => was,
        };
        // A view that's back, which the screen itself has held still;
        // one on the cell's newest it holds no more than the cursor.
        // And a screen taken in place of the cell's own is drawn over
        // where it stands: nothing counted on it finds a line on it
        // again, or on the cell's own once that's given back.
        if was.other || was.cleared.is_none() && seen.back >= was.back.max(1) {
            // Lines the cell added under a view the screen held are
            // lines under his cursor that weren't there: his editor's
            // window looks again as they're added (`update_topline`)
            // and goes on by as few as keep its margin under the
            // cursor, which rides up with its line till then. Left to
            // his next key, the view went on under that key instead
            // and took the cursor rows from where it stood. A search
            // being typed counts its view from the grid's own.
            let grown = !was.other && seen.back > was.back && !self.seeking().typed();
            let grown = shows && grown;
            if grown {
                let hidden = self.hidden(screen);
                view::bring(screen, &hidden, &self.bare);
                // Gone on as far as the cell's newest, it's a view
                // he's kept on all the same: these lines were added
                // under one the screen held, and none drawn again.
                self.screen.ward(true);
            }
            // A program that draws over its own screen moves his
            // text under a cursor nothing moves: a session's talk
            // going on is drawn again a row up, and the cursor was
            // left on whatever was drawn where his line had been
            // (Joel, 2026-12-10: "when new output is going on the
            // screen when i am in normal mode and cursoring, my
            // cursor gets all messed up"). No count finds a line
            // there, so he's put on the rows that read as his did,
            // the nearest to where he is; where none do he's left.
            // Given back, the cell's own screen holds none of them.
            if other {
                self.finds(screen, seen);
            }
            // Where that put him is where he's kept. Nothing asked
            // on a screen drawn over reads the line kept today: it
            // keeps nothing a view could be back by, and a look goes
            // by its rows alone. It's kept true all the same, so the
            // first thing that does read it is told the row he's on.
            let on = if grown || other {
                Stood::on(screen, &self.bare)
            } else {
                seen
            };
            // Rows still looked for from the talk's end are looked
            // for at the next look too: the view the count left him
            // is one the screen holds, and each look comes here.
            *stood = Some(Stood {
                ended: was.ended,
                ..on
            });
            return false;
        }
        // Following asks no count of lines: whatever the cell cleared
        // and however little it drew again, its newest is what's
        // wanted. A search being typed is of lines being read, as a
        // selection is, and counts where it began from where he's
        // kept: what's shown is held from its first key, from the
        // last line too.
        if was.follows(screen) && !self.seeking().typed() {
            was.follow(screen);
            // What the cell added fills the rows of nothing under
            // its last line before its newest takes the view on: as
            // many lines as scrolled off, or as the screen took the
            // cursor up with its line where it keeps no more of them.
            let grown = seen.off.saturating_sub(was.off);
            let grown = i32::try_from(grown).unwrap_or(i32::MAX);
            let grown = grown.max(was.line - seen.line);
            self.bare.set(self.bare.rows().saturating_sub(grown));
            *stood = Some(Stood::on(screen, &self.bare));
            return false;
        }
        // A cursor found off the line it was put on, no key of his
        // between, says the cell has cleared its lines again: the
        // screen leaves it on the first row it shows. The wait begins
        // again with that clearing, however long since the last, and
        // he's put on his line once more. Without this a session that
        // drew its talk shorter and then again left him at the top
        // of the window, on whatever was drawn there.
        let again = was.found.is_some_and(|down| down != seen.down());
        let was = Stood {
            cleared: if again { Some(now) } else { was.cleared },
            found: was.found.filter(|_| !again),
            ..was
        };
        // A cell that has taken too long has begun anew, whenever the
        // window next looks.
        let cleared = was.cleared.unwrap_or(now);
        if now.saturating_duration_since(cleared) >= REDRAWN {
            *stood = Some(seen);
            *self.read() = read::taken(screen);
            self.seeking().loses();
            return false;
        }
        if was.off >= self.keeps && (was.back > 0 || was.cleared.is_some() || emptied) {
            let (left, owed) = self.past_kept(screen, was, seen, cleared);
            *stood = Some(left);
            return owed;
        }
        // As many lines as were above what was shown: all the cell
        // has to have drawn for the view to be on them again.
        if seen.off >= was.off - was.back {
            was.put(screen, seen.off, self.keeps);
            self.bare.set(was.bare);
            // Drawn again, the talk may have other lines above his
            // than it had, which the count knows nothing of. A talk
            // that nothing has scrolled off draws over its own rows,
            // his among them, and isn't known to have cleared any.
            // Nor is one drawn again longer under a view no key has
            // said he's kept on since the window last looked, which
            // the screen wasn't left a line back for: there it's
            // the cursor found off its line that says so, as only a
            // clearing takes it, or more lines added than stood
            // over it, whose count puts him on his own rows first.
            let fewer = seen.back < was.back || seen.off < was.off;
            let taken = seen.down() != was.down();
            let anew = emptied || was.cleared.is_some() || fewer || taken;
            // Where no rows near the count read as his, the talk has
            // far more lines above them, or far fewer: they're as
            // far from its end as they were, and looked for there,
            // now and at each look after, the end being there only
            // once all of it is drawn.
            let ended = if anew && was.off > 0 {
                let found = self.finds(screen, was) || self.finds_near(screen, was, was.line);
                (!found).then_some((was.line, was.back, cleared))
            } else {
                was.ended
            };
            let on = Stood::on(screen, &self.bare);
            *stood = Some(Stood { ended, ..on });
            return false;
        }
        *stood = Some(Stood {
            cleared: Some(cleared),
            found: self.puts_early(screen, was, seen),
            ..was
        });
        true
    }

    /// Puts him on his line before the cell has drawn as many lines
    /// as stood above what he was shown, the once: how far down the
    /// talk that left him, or nothing while no row there is his.
    fn puts_early(&self, screen: &mut Term<Listener>, was: Stood, seen: Stood) -> Option<i64> {
        // His own line may be on the screen before as many lines are
        // above what was shown, and is all there'll be of it where
        // the talk is drawn again shorter than it was under a view
        // of its newest. The screen's clearing left the cursor on its
        // first row: it's put on his line, as far down the talk as it
        // was, and the view left on the newest until the rest is
        // there or the wait has run out. A row is one the cell has
        // drawn once lines have scrolled off again, each row having
        // then been its newest, or while it's no further down than
        // the cell's own cursor: a talk begun anew and ended above it
        // leaves him where the timeout does, not on a row of nothing.
        let under = i32::try_from(was.off - seen.off).unwrap_or(i32::MAX);
        let row = was.line.saturating_add(under);
        let drawn = if seen.off > 0 {
            screen.bottommost_line().0
        } else {
            screen.grid().cursor.point.line.0
        };
        // A talk drawn again shorter by more lines than stood under
        // his cursor ends above where the count has him, and no row
        // is his by it. What his rows read may be there all the same:
        // a block closed above him leaves them as far from the
        // talk's end as they were. Without this he was left on the
        // window's first row whenever a session folded a long
        // block away over what he was reading.
        let there = row <= drawn;
        was.found.or_else(|| {
            if there {
                was.put(screen, seen.off, self.keeps);
                self.finds(screen, was);
            } else if !self.finds_near(screen, was, row) {
                return None;
            }
            Some(Stood::on(screen, &self.bare).down())
        })
    }

    /// Begins a selection of a kind on the square the window's own
    /// cursor stands on, or makes the one standing that kind. The
    /// cursor is his from then, as after a key that moved it: one that
    /// went on following the cell's would leave the selection's end
    /// behind it.
    pub fn select(&self, span: Span) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        self.moved.store(true, Ordering::Relaxed);
        select::begin(&mut screen, span);
        self.selected().live = true;
        self.left(&mut screen, owed);
    }

    /// Selects again what he last selected here, as `g v` does in his
    /// editor: the kind it was, from where it began to where the
    /// cursor stood as it ended, which the cursor goes back to, the
    /// view after it. Over a selection he's making the two change
    /// places, as they do there. It's found by what its rows read,
    /// wherever the cell's talk has since taken them (`select::Past`);
    /// the kind it is, or why nothing is selected again.
    pub fn again(&self) -> Result<Span, &'static str> {
        let mut made = Err("nothing selected here yet");
        let kept = self.wanted.load(Ordering::Relaxed);
        self.reselects(|screen| {
            let mut selected = self.selected();
            let Some((past, wanted)) = selected.past.clone() else {
                return;
            };
            let making = selected.live.then(|| select::past(screen)).flatten();
            let Some(span) = select::again(screen, &past) else {
                made = Err("what was selected is no longer on the screen");
                return;
            };
            selected.live = true;
            selected.past = making.map(|now| (now, kept)).or(Some((past, wanted)));
            self.wanted.store(wanted, Ordering::Relaxed);
            made = Ok(span);
        });
        made
    }

    /// Takes the window's own cursor to the selection's other end, as
    /// `o` does while his editor selects: what's selected stays, the
    /// keys then moving the end they hadn't, and the view goes after
    /// the cursor as it goes after a key's. The column a run of j and
    /// k kept is let go, as Vim's is. Nothing with no selection.
    pub fn other_end(&self) {
        self.reselects(select::other);
    }

    /// Takes one of Vim's objects into the selection, `times` over,
    /// as `iw` and `aw` take a word while his editor selects: by
    /// letters from then on, or by lines for a paragraph, the cursor
    /// at the end the keys move and the view after it. The column a
    /// run of j and k kept is let go. The kind it then is, where it
    /// took one: nothing changes with no selection, or where the
    /// screen holds nothing of the object.
    pub fn object(&self, object: Object, times: u32) -> Option<Span> {
        let mut took = None;
        self.reselects(|screen| took = select::object(screen, object, times));
        took
    }

    /// Has `change` move the selection's ends and the window's own
    /// cursor with them, by no motion of the cursor's own, and takes
    /// the view after the cursor.
    fn reselects(&self, change: impl FnOnce(&mut Term<Listener>)) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        self.moved.store(true, Ordering::Relaxed);
        self.wanted.store(NOWHERE, Ordering::Relaxed);
        change(&mut screen);
        let hidden = self.hidden(&screen);
        view::bring(&mut screen, &hidden, &self.bare);
        self.left(&mut screen, owed);
    }

    /// Puts out the selection, where the screen holds one.
    pub fn unselect(&self) {
        let mut screen = self.screen.lock();
        if self.keeps(&screen) {
            // Normal's cursor stands on no line's break: it comes
            // back to the line's last letter, as Vim's does.
            let column = screen.vi_mode_cursor.point.column.0;
            settle(&mut screen, column, false);
        }
        screen.selection = None;
        // From the last line the cell is followed again.
        self.lets_go(&screen);
    }

    /// How much the screen's selection holds, while it holds one: the
    /// cell takes it away by drawing over what was selected.
    pub fn picked(&self) -> Option<Picked> {
        let mut screen = self.screen.lock();
        self.taking(&mut screen, select::picked)
    }

    /// The selection with each closed fold an end of it is in held
    /// whole, which is what Vim's Visual area holds of a closed fold
    /// and what its operators take.
    fn taken(&self, screen: &Term<Listener>) -> Option<Selection> {
        // With nothing selected there's no fold to look for, which
        // is reading every line the screen keeps at each drawing.
        screen.selection.as_ref()?;
        let hidden = self.hidden(screen);
        let kept = screen.topmost_line().0;
        select::whole(screen, |line| {
            let (first, last) = hidden.fold(line.0 - kept + 1)?;
            Some((Line(first + kept - 1), Line(last + kept - 1)))
        })
    }

    /// Reads the screen with its selection holding those folds whole,
    /// and leaves the selection as he made it: its ends are still
    /// where it began and where the cursor is, so it goes on with
    /// the cursor out of a fold as it came in.
    fn taking<Read>(
        &self,
        screen: &mut Term<Listener>,
        read: impl FnOnce(&Term<Listener>) -> Read,
    ) -> Read {
        let whole = self.taken(screen);
        let made = std::mem::replace(&mut screen.selection, whole);
        let read = read(screen);
        screen.selection = made;
        read
    }

    /// Whether the screen holds a selection.
    pub fn selects(&self) -> bool {
        select::held(&self.screen.lock())
    }

    /// What's selected, as his clipboard takes it, a line the screen
    /// wrapped as one and whole lines each with their end, with how
    /// much that is; nothing where the screen holds no selection. A
    /// closed fold it starts or ends in is copied whole. The
    /// cursor goes to the selection's start, where his editor leaves
    /// one once it has copied, and what was selected stays held for
    /// the window to leave lit a moment.
    pub fn yanked(&self) -> Option<(String, Picked)> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        self.keeps(&screen);
        let (picked, text, start) = self.taking(&mut screen, |screen| {
            let text = select::copied(screen);
            (select::picked(screen), text, select::start(screen))
        });
        let (picked, text, start) = (picked?, text?, start?);
        self.rests_once_copied(&mut screen, start, owed);
        Some((text, picked))
    }

    /// Takes the window's own cursor to the square his editor's goes
    /// to once it has copied, and the view after it. The column a
    /// run of j and k kept is let go, as Vim's is.
    fn rests_once_copied(&self, screen: &mut Term<Listener>, goes: Point, owed: bool) {
        screen.vi_mode_cursor.point.line = goes.line;
        settle(screen, goes.column.0, false);
        let hidden = self.hidden(screen);
        view::bring(screen, &hidden, &self.bare);
        self.wanted.store(NOWHERE, Ordering::Relaxed);
        self.left(screen, owed);
    }

    /// What `y` takes from the window's own cursor, `times` over, as
    /// his clipboard takes it, with how much that is: whole lines,
    /// one of Vim's objects or what a motion crosses, as his
    /// editor's operator takes it.
    /// It's held as a selection is, for the window to leave lit a
    /// moment, and the cursor goes where his editor's does once it
    /// has copied. Nothing where the screen holds nothing of it.
    pub fn operated(&self, taken: Taken, times: u32) -> Option<(String, Picked)> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        self.takes(&mut screen, (taken, times), owed)
    }

    /// What `operated` does once the screen is his to read: takes
    /// it, holds it lit and rests the cursor.
    fn takes(
        &self,
        screen: &mut Term<Listener>,
        (taken, times): (Taken, u32),
        owed: bool,
    ) -> Option<(String, Picked)> {
        self.moved.store(true, Ordering::Relaxed);
        self.keeps(screen);
        let took = select::operated(screen, taken, times);
        let (picked, text) = self.taking(screen, |screen| {
            (select::picked(screen), screen.selection_to_string())
        });
        self.rests_once_copied(screen, took.goes, owed);
        Some((took.copied(text?), picked?))
    }

    /// Moves what's shown through the lines scrolled off the top, as
    /// his editor's keys for it move its window. By half a screen the
    /// window's own cursor goes as many lines as the view does; by a
    /// whole one it's left his margin from the edge reading goes on
    /// from; by lines the view alone moves, until the cursor is
    /// within the margin of an edge. Through all of those it keeps
    /// its column, and so it does to a row of the view, which H, M
    /// and L take it to with the view left alone (`view::onto`), and
    /// to an end or a line a count names, as his editor's does with
    /// `startofline` off. To an end it goes to that end's line: to
    /// the last, a window that shows it already stays where it is,
    /// as his editor's does, with whatever rows of nothing a key
    /// left under it.
    pub fn scroll(&self, by: Move) {
        self.scrolls(by, true);
    }

    /// Takes the view and the window's own cursor to the cell's
    /// newest as the keys go back to the cell: where G goes, but no
    /// jump of his, as going to type in his editor's terminal is
    /// none.
    pub fn newest(&self) {
        self.scrolls(Move::Bottom, false);
    }

    /// Scrolls as `scroll` says, and leaves the place gone from
    /// where the key is a jump and `jump` says it's one of his.
    fn scrolls(&self, by: Move, jump: bool) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        self.moved.store(true, Ordering::Relaxed);
        let was = screen.vi_mode_cursor.point.line;
        // To an end, a line a count names or a row of the view is a
        // jump, as his editor's G, gg, H, M and L are; a percent past
        // a hundred goes nowhere, and is none.
        let jumps = jump
            && match by {
                Move::Top | Move::Bottom | Move::Line(_) | Move::Onto(..) => true,
                Move::Percent(count) => view::hundredths(&screen, count).is_some(),
                _ => false,
            };
        let from = jumps.then(|| jumps::place(&screen));
        // The cursor comes to the column a run of j and k wants, or
        // the one it's in, wherever a shorter line leaves it: his
        // editor keeps both through these keys.
        let wanted = match self.wanted.load(Ordering::Relaxed) {
            NOWHERE => screen.vi_mode_cursor.point.column.0,
            wanted => wanted,
        };
        self.wanted.store(wanted, Ordering::Relaxed);
        let hidden = self.hidden(&screen);
        let bare = &self.bare;
        match by {
            Move::Lines(lines) => view::lines(&mut screen, &hidden, bare, lines),
            Move::Half { back } => match self.half.load(Ordering::Relaxed) {
                0 => view::half(&mut screen, &hidden, bare, back),
                lines => view::along(
                    &mut screen,
                    &hidden,
                    bare,
                    if back { lines } else { -lines },
                ),
            },
            Move::Along(lines) => {
                self.half.store(lines.saturating_abs(), Ordering::Relaxed);
                view::along(&mut screen, &hidden, bare, lines);
            }
            Move::Screens(back) => view::pages(&mut screen, &hidden, bare, back),
            Move::Top => {
                bare.set(0);
                screen.scroll_display(Scroll::Top);
                screen.vi_mode_cursor.point.line = screen.topmost_line();
            }
            Move::Bottom => {
                // Rows of nothing stay under a last line that's shown
                // already, counted from the newest the screen goes to.
                view::rests(&mut screen, &hidden, bare, true);
                screen.scroll_display(Scroll::Bottom);
                screen.vi_mode_cursor.point.line = screen.bottommost_line();
            }
            Move::Line(count) => view::to(&mut screen, &hidden, bare, count),
            Move::Percent(count) => view::percent(&mut screen, &hidden, bare, count),
            Move::Put(at) => view::put(&mut screen, &hidden, bare, at),
            Move::Onto(at, count) => view::onto(&mut screen, &hidden, bare, at, count),
        }
        // On the line it was on the cursor is left where it is, even
        // past the line's last letter, where the cell's own may be.
        if screen.vi_mode_cursor.point.line != was {
            let breaks = self.breaks(&screen);
            settle(&mut screen, wanted, breaks);
        }
        select::follow(&mut screen);
        if let Some(from) = from {
            self.jumped(&screen, from);
        }
        self.left(&mut screen, owed);
    }

    /// The parts the cell's screen falls into, with all that scrolled
    /// off it, and the row the window's own cursor stands on, as many
    /// down from the first the screen keeps as a part says its own.
    pub fn outline(&self) -> (Vec<Part>, usize) {
        let screen = self.screen.lock();
        let parts = match self.heads {
            Some(ground) => outline::heads::of(&screen, ground),
            None => outline::of(&screen),
        };
        (parts, outline::stands(&screen))
    }

    /// Takes the window's own cursor to a row of the outline's, the
    /// view with it, as his editor goes to the line of a list's row.
    pub fn goes_to(&self, row: usize) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        self.moved.store(true, Ordering::Relaxed);
        self.wanted.store(NOWHERE, Ordering::Relaxed);
        seat(&mut screen);
        let from = jumps::place(&screen);
        let back = screen.grid().display_offset();
        outline::go(&mut screen, row);
        self.settles(&mut screen, back);
        select::follow(&mut screen);
        self.jumped(&screen, from);
        self.left(&mut screen, owed);
    }

    /// Takes the window's own cursor from part to part of the screen,
    /// the view with it, as his editor's `]]` and `[[` go from heading
    /// to heading of a page: `times` parts on, or back. The parts are
    /// read as the key is pressed, since none is kept between keys.
    pub fn part(&self, back: bool, times: u32) {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        self.moved.store(true, Ordering::Relaxed);
        self.wanted.store(NOWHERE, Ordering::Relaxed);
        seat(&mut screen);
        let from = jumps::place(&screen);
        let row = match self.heads {
            Some(ground) => outline::heads::along(&screen, ground, back, times),
            None => outline::along(&screen, back, times),
        };
        let back = screen.grid().display_offset();
        outline::go(&mut screen, row);
        self.settles(&mut screen, back);
        select::follow(&mut screen);
        self.jumped(&screen, from);
        self.left(&mut screen, owed);
    }

    /// The screen's search as it stands, whatever became of the last
    /// to hold it: a search holds nothing half done between its steps.
    fn seeking(&self) -> MutexGuard<'_, Seeking> {
        self.seeking.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Searches the screen and all that scrolled off it as Vim's `/`,
    /// `?`, `n`, `N`, `*` and `#` search a buffer, the window's own cursor going
    /// to what's found and the view with it, and says how a search
    /// that was to go somewhere came out.
    pub fn seek(&self, seek: &Seek) -> Option<Found> {
        let mut screen = self.screen.lock();
        let owed = self.hold(&mut screen, Instant::now());
        seat(&mut screen);
        let mut seeking = self.seeking();
        if *seek != Seek::Unlights {
            self.moved.store(true, Ordering::Relaxed);
            self.wanted.store(NOWHERE, Ordering::Relaxed);
        }
        let from = seeking.from(&screen);
        // A search that goes somewhere is a jump from where it
        // began, which one being typed has taken the cursor from.
        if matches!(seek, Seek::Keeps { .. }) {
            seeking.drops(&mut screen);
        }
        let began = jumps::place(&screen);
        let found = match seek {
            Seek::Tries { said, back } => {
                seeking.tries(&mut screen, said, *back, owed);
                // A search being typed takes the cursor by the
                // screen's own view, which may be out over a window
                // left past the end.
                view::fills(&screen, &self.hidden(&screen), &self.bare);
                None
            }
            Seek::Drops => {
                let began = seeking.drops(&mut screen);
                // A cell that still owes his lines puts him back, once
                // they're drawn, where the key before this left him:
                // on the match given up, were that not moved to where
                // the search began.
                if owed {
                    let mut stood = self.stood();
                    *stood = stood.map(|was| was.began(began));
                }
                None
            }
            Seek::Unlights => {
                seeking.unlights();
                None
            }
            Seek::Keeps { said, back } => {
                // A cell that still owes his lines puts him back on
                // the match he was last on, and the rows kept read
                // where the search began: none are looked for, and
                // the count alone puts him.
                if owed {
                    *self.read() = None;
                }
                Some(seeking.keeps(&mut screen, said, *back))
            }
            Seek::Again { turned, times } => Some(seeking.again(&mut screen, *turned, *times)),
            Seek::Word { back, times } => Some(seeking.word(&mut screen, *back, *times)),
            Seek::Part { back, times } => Some(seeking.part(&mut screen, *back, *times)),
            Seek::Picked { back, times } => {
                // A closed fold an end of it is in is held whole, as
                // what's copied holds it.
                let held = self.taking(&mut screen, |screen| {
                    screen.selection_to_string().zip(select::first(screen))
                });
                Some(held.map_or(Found::Wordless, |(text, first)| {
                    seeking.picked(&mut screen, (&text, first), *back, *times)
                }))
            }
        };
        // Where he's left is said to the screen with the search read
        // anew, which this hold of it would keep waiting.
        drop(seeking);
        // What's found in a closed fold opens it, as Vim's search does.
        if matches!(found, Some(Found::At(_))) {
            self.opens_over(&screen);
            self.settles(&mut screen, from);
            self.jumped(&screen, began);
        }
        // A search over a selection takes its end to what's found.
        select::follow(&mut screen);
        self.left(&mut screen, owed);
        found
    }

    /// Takes up the pattern another cell's screen was last searched
    /// for, lit or not as it is there, as Vim's last search is the
    /// editor's and no one buffer's.
    pub fn seeks_as(&self, other: &Self) {
        let carried = other.seeking().carried();
        *self.seeking() = carried;
    }

    /// The pattern the search keeps for `n` and `N`, as his editor
    /// would write it.
    pub fn sought(&self) -> Option<String> {
        self.seeking().said().map(str::to_owned)
    }

    /// Where the match the window's own cursor stands on is among all
    /// the search found, while it stands on one.
    pub fn found(&self) -> Option<Place> {
        let screen = self.screen.lock();
        self.seeking().place(&screen)
    }

    /// Lights what the search found on the rows shown, over what
    /// `draw` drew there: each square keeps its letter and its
    /// underline, and takes the colours of a match.
    pub fn light(&self, frame: &mut Frame, lit: &Lit) {
        let screen = self.screen.lock();
        let rows = self.rows(&screen);
        // Closed folds draw lines up from under the screen's own view,
        // or down from over it on its newest, and what's found on
        // those is lit as well.
        let view = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
        let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
        let ends = |row: &Row| match row {
            Row::Line(line) => (*line, *line),
            Row::Closed { from, to, .. } => (*from, *to),
        };
        let over = rows.first().map_or(0, |row| -back - ends(row).0);
        let under = rows.last().map_or(0, |row| ends(row).1 + 1 + back - view);
        let found = self.seeking().lights(&screen, over.max(under).max(0));
        let stands = screen.mode().contains(TermMode::VI);
        let cursor = screen.vi_mode_cursor.point;
        // A closed fold's row is said in the one style from edge to
        // edge, as his editor's is, and lit over that where selected.
        let closed = |(_, row): &(u16, &Row)| matches!(row, Row::Closed { .. });
        for (row, _) in (0..self.size.rows).zip(&rows).filter(closed) {
            for column in 0..self.size.columns {
                let mut square = frame.get(column, row).clone();
                square.style = lit.folded;
                frame.set(column, row, square);
            }
        }
        self.light_selected(&screen, frame, lit.selected, &rows);
        for matched in found {
            let on_it = stands && matched.contains(&cursor);
            let style = if on_it { lit.current } else { lit.found };
            let mut point = *matched.start();
            loop {
                if let Some((column, row)) = self.shown_at(point, &rows) {
                    let mut square = frame.get(column, row).clone();
                    square.style = Style {
                        under: square.style.under,
                        under_ink: square.style.under_ink,
                        ..style
                    };
                    frame.set(column, row, square);
                }
                if point >= *matched.end() {
                    break;
                }
                point = point.add(&*screen, Boundary::None, 1);
            }
        }
    }

    /// Gives each square selected on the rows shown the selection's
    /// ground, under the ink and the looks the cell drew it in, as his
    /// editor's selection keeps a buffer's colours. A match lit there
    /// is drawn over it after, so a search made over a selection
    /// still shows what it found. A row is lit as far as its letters
    /// go and one square on, for the line's end, as his editor lights
    /// one: the screen would hold every blank square to the window's
    /// edge selected. A closed fold the selection holds is lit from
    /// edge to edge, as its row is said.
    fn light_selected(
        &self,
        screen: &Term<Listener>,
        frame: &mut Frame,
        ground: Color,
        rows: &[Row],
    ) {
        let taken = self.taken(screen);
        let Some(range) = taken.and_then(|held| held.to_range(screen)) else {
            return;
        };
        for (row, shown) in (0..self.size.rows).zip(rows) {
            // A closed fold is held whole or not at all, so its first
            // line says for its row.
            let (line, ends) = match shown {
                Row::Line(line) => (*line, screen.grid()[Line(*line)].line_length().0),
                Row::Closed { from, .. } => (*from, usize::from(self.size.columns)),
            };
            let line = Line(line);
            for column in 0..self
                .size
                .columns
                .min(u16::try_from(ends + 1).unwrap_or(u16::MAX))
            {
                if !range.contains(Point::new(line, Column(usize::from(column)))) {
                    continue;
                }
                let mut square = frame.get(column, row).clone();
                if ground == Color::Reset {
                    square.style = square.style.looking(Looks::INVERSE);
                } else {
                    square.style.ground = ground;
                }
                frame.set(column, row, square);
            }
        }
    }

    /// Where a square of the screen is in the window, by the rows it
    /// shows; nowhere, for one out of view or in a closed fold.
    fn shown_at(&self, point: Point, rows: &[Row]) -> Option<(u16, u16)> {
        let row = rows
            .iter()
            .position(|row| *row == Row::Line(point.line.0))?;
        let row = u16::try_from(row).ok()?;
        let column = u16::try_from(point.column.0).ok()?;
        (row < self.size.rows && column < self.size.columns).then_some((column, row))
    }

    /// How many rows back from the cell's newest what's shown is,
    /// a closed fold one row.
    pub fn back(&self) -> usize {
        let screen = self.screen.lock();
        view::back(&screen, &self.hidden(&screen), &self.bare)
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
        let mut screen = self.screen.lock();
        // Whatever the cell drew since the window last looked is in
        // what's drawn now, so he's kept on his lines in it too.
        self.looks(&mut screen, Instant::now());
        seat(&mut screen);
        let rows = self.rows(&screen);
        let content = screen.renderable_content();
        let columns = self
            .size
            .columns
            .min(u16::try_from(screen.columns()).unwrap_or(u16::MAX));
        for (row, shown) in (0..self.size.rows).zip(&rows) {
            match shown {
                Row::Line(line) => {
                    let squares = &screen.grid()[Line(*line)];
                    for column in 0..columns {
                        let square = &squares[Column(usize::from(column))];
                        frame.set(column, row, drawn(square, content.colors));
                    }
                }
                Row::Closed { says, .. } => {
                    frame.write(0, row, says, Style::default(), self.size.columns);
                }
            }
        }
        // The window's own cursor is Normal's: a block that holds
        // still, whatever shape the cell gave its own.
        let stands = screen.mode().contains(TermMode::VI);
        let shape = match content.cursor.shape {
            _ if stands => Shape::Block,
            CursorShape::Hidden => return None,
            CursorShape::Block | CursorShape::HollowBlock => Shape::Block,
            CursorShape::Underline => Shape::Line,
            CursorShape::Beam => Shape::Bar,
        };
        // On a closed fold it stands at the row's start, as Vim's does.
        let at = content.cursor.point;
        let row = rows.iter().position(|row| row.holds(at.line.0))?;
        let within = matches!(rows[row], Row::Line(_));
        let column = if within { at.column.0 } else { 0 };
        let (column, row) = (u16::try_from(column).ok()?, u16::try_from(row).ok()?);
        if row >= self.size.rows || column >= self.size.columns {
            return None;
        }
        Some(Caret {
            column,
            row,
            shape,
            blinks: !stands && screen.cursor_style().blinking,
        })
    }
}

/// What the wanted column is while no run of j and k has one.
const NOWHERE: usize = usize::MAX;

/// The column wanted once a key has gone to a line's end: past any
/// line's last, so that j and k keep to each line's end, as Vim's
/// do after `$`.
const LINE_END: usize = usize::MAX - 1;

/// Brings the window's own cursor, gone to another line, to the column
/// wanted for it, or to the line's last letter where the line is
/// shorter, as Vim's j and k do: the screen's own keys keep the column
/// over squares that hold nothing, where no cursor of his ever stands.
/// Where it `breaks`, since he's selecting, it may stand a square past
/// that letter, on the line's break, as Vim's Visual cursor may: on a
/// row whose letters reach the window's edge there's no such square.
fn settle(screen: &mut Term<Listener>, wanted: usize, breaks: bool) {
    let line = screen.vi_mode_cursor.point.line;
    let length = screen.grid()[line].line_length().0;
    let last = if breaks {
        length.min(screen.last_column().0)
    } else {
        length.saturating_sub(1)
    };
    let mut point = Point::new(line, Column(wanted.min(last)));
    if point.column.0 > 0 && words::spilt(screen, point) {
        point.column -= 1;
    }
    screen.vi_mode_cursor.point = point;
}

/// Keeps the window's own cursor on a line the screen holds. A cell
/// that takes the other screen, as a full-screen program does, leaves
/// what scrolled off behind, and the screen doesn't bring this cursor
/// along: read where it was left, it's on no line at all.
fn seat(screen: &mut Term<Listener>) {
    let (top, bottom) = (screen.topmost_line(), screen.bottommost_line());
    let point = &mut screen.vi_mode_cursor.point;
    point.line = point.line.clamp(top, bottom);
}

/// Puts the cursor on `line` and what's shown so that the line is
/// on the window's row `over`, or as near that as the screen has
/// lines for.
fn shown_on(screen: &mut Term<Listener>, line: i32, over: i32) {
    screen.vi_mode_cursor.point.line = Line(line);
    seat(screen);
    let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
    let by = over.saturating_sub(line) - back;
    if by != 0 {
        screen.scroll_display(Scroll::Delta(by));
    }
}

/// Moves the window's own cursor once, as Vim's key for the motion
/// moves one. By a square or a line the screen's own key is Vim's; a
/// word and a line's ends are found here, since the screen's own keys
/// for them stop where Vim's don't, as is a letter of the line, the
/// one of them that `which` counts to.
fn step(screen: &mut Term<Listener>, motion: Motion, which: u32, breaks: bool) {
    let stands = screen.vi_mode_cursor.point;
    let moved = match motion {
        Motion::Left => return screen.vi_motion(ViMotion::Left),
        Motion::Down => return screen.vi_motion(ViMotion::Down),
        Motion::Up => return screen.vi_motion(ViMotion::Up),
        Motion::Right => {
            screen.vi_motion(ViMotion::Right);
            // Vim's l stops on a line's last letter, or a square on
            // while he selects, where the screen's own key goes on
            // over squares that hold nothing.
            let now = screen.vi_mode_cursor.point;
            let ends = screen.grid()[now.line].line_length().0 + usize::from(breaks);
            if now.line == stands.line && now.column.0 >= ends {
                screen.vi_mode_cursor.point = stands;
            }
            return;
        }
        Motion::WordOn | Motion::BigWordOn | Motion::WordEnd | Motion::BigWordEnd => {
            onward(screen, motion, breaks)
        }
        Motion::WordBack => words::back(screen, stands, Word::Small),
        Motion::BigWordBack => words::back(screen, stands, Word::Big),
        Motion::WordEndBack => words::end_back(screen, stands, Word::Small),
        Motion::BigWordEndBack => words::end_back(screen, stands, Word::Big),
        Motion::LineStart => {
            // The screen's own key to a line's start stops first at
            // the start of a row the line wrapped onto: twice is the
            // line's, as Vim's one is.
            screen.vi_motion(ViMotion::First);
            return screen.vi_motion(ViMotion::First);
        }
        Motion::LineFirst | Motion::FirstBelow | Motion::FirstAbove | Motion::FirstHere => {
            words::first_letter(screen, stands)
        }
        // The screen's own key to a line's end goes on to its last
        // square once there, which Vim's never does.
        Motion::LineEnd => on_break(screen, line_end(screen), breaks),
        Motion::Letter(to) => letters::to(screen, stands, to, which),
        Motion::Column => column(screen, which, breaks),
        Motion::Match => brackets::to(screen, stands),
        // Gone by `paragraph`, which is told whether an end will do.
        Motion::ParagraphOn | Motion::ParagraphBack => return,
    };
    screen.vi_mode_cursor.point = moved;
}

/// Moves the window's own cursor a paragraph on or back, as Vim's `}`
/// and `{` move one (`words::paragraph`), and says whether there was
/// one to go by: to the first square of a line that holds nothing or
/// of the first line, and on from the last paragraph to the last
/// line's last letter. `ends` says an end of the screen's lines is
/// somewhere to go: it is for the last paragraph asked alone.
fn paragraph(screen: &mut Term<Listener>, motion: Motion, ends: bool) -> bool {
    let back = motion == Motion::ParagraphBack;
    let from = screen.vi_mode_cursor.point.line;
    let Some(line) = words::paragraph(screen, from, back, ends) else {
        return false;
    };
    screen.vi_mode_cursor.point = Point::new(line, Column(0));
    if !back && line == screen.bottommost_line() {
        screen.vi_mode_cursor.point = line_end(screen);
    }
    true
}

/// Where Vim's `$` takes the window's own cursor: the last square that
/// holds anything on the line it's on, over every row the screen
/// wrapped that line across, or the line's first square where it holds
/// nothing.
fn line_end(screen: &Term<Listener>) -> Point {
    let grid = screen.grid();
    let wraps = |line: Line| {
        grid[line][screen.last_column()]
            .flags
            .contains(Flags::WRAPLINE)
    };
    let from = screen.vi_mode_cursor.point.line;
    let mut first = from;
    while first > screen.topmost_line() && wraps(first - 1) {
        first -= 1;
    }
    let mut line = from;
    while line < screen.bottommost_line() && wraps(line) {
        line += 1;
    }
    loop {
        let held = (0..screen.columns())
            .rev()
            .map(Column)
            .find(|column| grid[line][*column].c != ' ');
        match held {
            Some(column) => return Point::new(line, column),
            None if line == first => return Point::new(first, Column(0)),
            None => line -= 1,
        }
    }
}

/// Where Vim's `w`, `e`, `W` and `E` take the window's own cursor:
/// to the next word's start or end, and with no word left on the
/// screen to the last letter of the one it's on, or while he selects
/// to the break past it, as Vim's Visual cursor goes to the end of
/// a buffer's last line.
fn onward(screen: &Term<Listener>, motion: Motion, breaks: bool) -> Point {
    let stands = screen.vi_mode_cursor.point;
    let big = matches!(motion, Motion::BigWordOn | Motion::BigWordEnd);
    let word = if big { Word::Big } else { Word::Small };
    let found = if matches!(motion, Motion::WordOn | Motion::BigWordOn) {
        words::next(screen, stands, word)
    } else {
        words::ends(screen, stands, word).ok_or(stands)
    };
    found.unwrap_or_else(|left| on_break(screen, left, breaks))
}

/// The square of a line's break, one past its `last` letter, where
/// Vim's Visual cursor stands after `$`: the letter itself where it
/// doesn't break, since he isn't selecting, or where its row has no
/// square past it. A line that holds nothing breaks on its first.
fn on_break(screen: &Term<Listener>, last: Point, breaks: bool) -> Point {
    let holds = screen.grid()[last.line][last.column].c != ' ';
    if breaks && holds && last.column < screen.last_column() {
        Point::new(last.line, last.column + 1)
    } else {
        last
    }
}

/// How far along its line Vim's `|` is asked to go after a count: the
/// count's own square, the first being none along.
fn along(nth: u32) -> usize {
    usize::try_from(nth.saturating_sub(1)).unwrap_or(usize::MAX)
}

/// The square Vim's `|` is asked for: the `nth` of the line the
/// cursor's on, counted over every row the screen wrapped that line
/// across, whether or not the line holds as many.
fn asked(screen: &Term<Listener>, nth: u32) -> Point {
    let first = words::rows(screen, screen.vi_mode_cursor.point.line).0;
    let across = screen.columns();
    let down = (along(nth) / across).min(screen.total_lines());
    let row = first + i32::try_from(down).unwrap_or(i32::MAX);
    Point::new(row, Column(along(nth) % across))
}

/// Where Vim's `|` takes the window's own cursor: the square asked
/// for, or the line's last letter where it holds fewer, or its break
/// where he's selecting.
fn column(screen: &Term<Listener>, nth: u32, breaks: bool) -> Point {
    asked(screen, nth).min(on_break(screen, line_end(screen), breaks))
}

/// The column j and k keep to after `|` was asked for the `nth`
/// square: that square's, on whichever row of a wrapped line the
/// cursor came to it, and where the line was too short to hold it
/// the count's own, as Vim's keep it, which on a screen narrower
/// than the count is each row's end.
fn kept_after_column(screen: &Term<Listener>, nth: u32) -> usize {
    let stands = screen.vi_mode_cursor.point;
    if stands == asked(screen, nth) {
        stands.column.0
    } else {
        along(nth)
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
    use crate::modes::{Letter, Put};
    use crate::seek::End;

    const SIZE: Size = Size {
        columns: 40,
        rows: 6,
        square: (0, 0),
    };

    /// How long an idle host may take over a shell's first words.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// A screen with room for his editor's margin over and under a
    /// cursor, which one of six rows hasn't: there a cursor is kept
    /// in the middle row, whatever the key.
    pub(super) const TALL: Size = Size { rows: 12, ..SIZE };

    /// Joins a cell that is a shell running `script`, and waits until
    /// its screen shows `wanted` or it has gone.
    fn shown(script: &str, wanted: &str) -> (Joined, Frame, Option<Caret>) {
        shown_in(script, wanted, SIZE)
    }

    /// The same on a screen of another size.
    pub(super) fn shown_in(
        script: &str,
        wanted: &str,
        size: Size,
    ) -> (Joined, Frame, Option<Caret>) {
        let (tell, told) = mpsc::channel();
        let words = ["sh".to_owned(), "-c".to_owned(), script.to_owned()];
        let joined = Joined::start(&words, size, move |event| {
            let _ = tell.send(event);
        })
        .expect("a shell joins");
        let started = Timed::start();
        loop {
            let mut frame = Frame::new(size.columns, size.rows);
            let caret = joined.draw(&mut frame);
            let found = (0..size.rows).any(|row| frame.row_text(row).contains(wanted));
            if found || !started.within(PATIENCE) {
                return (joined, frame, caret);
            }
            let _ = told.recv_timeout(Duration::from_millis(200));
        }
    }

    #[test]
    fn a_cell_s_join_alone_says_its_viewer_draws_the_session_s_line() {
        // What the words find in their own environment, and whether
        // the screen is said to be an xterm's, which every join is.
        let script = "printf '%s as %s.' \"${MYCELIUM_VIEWER_FEATURES-nothing}\" \"$TERM\"; \
                      sleep 30";
        let (_cell, frame, _) = shown(script, ".");
        assert_eq!(
            frame.row_text(0),
            "status as xterm-256color.",
            "what a cell's join says of its viewer"
        );
        let words = ["sh".to_owned(), "-c".to_owned(), script.to_owned()];
        let record = Joined::start_keeping(&words, SIZE, HISTORY, |_| {});
        let record = record.expect("a shell joins");
        awaits(&record, "it never drew", |record| {
            row(record, 0).contains('.')
        });
        assert_eq!(
            row(&record, 0),
            "nothing as xterm-256color.",
            "a join that is no session's viewer said it draws a line"
        );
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

    /// The cursor the screen shows, and the words on its row.
    pub(super) fn stood(joined: &Joined) -> ((u16, u16), String) {
        let size = joined.size();
        let mut frame = Frame::new(size.columns, size.rows);
        let caret = joined.draw(&mut frame).expect("a cursor is shown");
        ((caret.column, caret.row), frame.row_text(caret.row))
    }

    #[test]
    fn the_window_s_own_cursor_is_a_steady_block_whatever_the_cell_asked_of_its_own() {
        // The cell asks a beam that blinks, as a prompt being typed at.
        let script = "printf '\\033[5 qhere'; sleep 30";
        let (joined, _, _) = shown(script, "here");
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        let mut caret = Caret {
            column: 4,
            row: 0,
            shape: Shape::Bar,
            blinks: true,
        };
        awaits(&joined, "the cell's beam", |joined| {
            joined.draw(&mut Frame::new(SIZE.columns, SIZE.rows)) == Some(caret)
        });
        joined.stand(true);
        (caret.shape, caret.blinks) = (Shape::Block, false);
        assert_eq!(joined.draw(&mut frame), Some(caret));
    }

    #[test]
    fn the_window_s_own_cursor_starts_at_the_cell_s_and_goes_as_vim_s_keys_go() {
        let script = "printf 'one two three\\nfour five\\n\\nseven'; sleep 30";
        let (joined, _, rests) = shown(script, "seven");
        // Until the window stands on the cell nothing moves.
        for motion in [Motion::LineStart, Motion::LineEnd, Motion::Up] {
            joined.go(motion, 1);
        }
        assert_eq!(stood(&joined).0, (5, 3), "the cell's own cursor moved");
        joined.stand(true);
        assert!(
            !joined.mode().contains(TermMode::VI),
            "that the window stands on it is said as a mode of the cell's"
        );
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        let block = Caret {
            column: 5,
            row: 3,
            shape: Shape::Block,
            blinks: false,
        };
        assert_eq!(joined.draw(&mut frame), Some(block));
        let goes = [
            (Motion::Up, 2, (5, 1)),
            (Motion::LineStart, 1, (0, 1)),
            (Motion::WordOn, 1, (5, 1)),
            (Motion::WordEnd, 1, (8, 1)),
            (Motion::WordBack, 1, (5, 1)),
            (Motion::WordBack, 1, (0, 1)),
            // The word after a line's last is the next line's first,
            // and a line with nothing on it is a stop of its own, as
            // Vim's `w` has it.
            (Motion::WordOn, 2, (0, 2)),
            (Motion::WordOn, 1, (0, 3)),
            // A line's end is its last letter, and stays so.
            (Motion::LineEnd, 1, (4, 3)),
            (Motion::LineEnd, 1, (4, 3)),
            // A line with nothing on it holds the cursor on its first
            // square, ends where it starts, and has nowhere to go by l.
            (Motion::Up, 1, (0, 2)),
            (Motion::LineEnd, 1, (0, 2)),
            (Motion::Left, 99, (0, 2)),
            (Motion::Right, 3, (0, 2)),
            // After a line's end, and an h and an l that went
            // nowhere, j goes to the next line's end, as Vim's does.
            (Motion::Down, 1, (4, 3)),
            // A line's first letter is its first square where no
            // indent stands before it, however many are asked.
            (Motion::LineEnd, 1, (4, 3)),
            (Motion::LineFirst, 3, (0, 3)),
            // However many are asked, it stops at an end.
            (Motion::Down, 99, (0, 5)),
            (Motion::Up, 99, (0, 0)),
            (Motion::LineEnd, 1, (12, 0)),
            // And l stops on a line's last letter, as Vim's does.
            (Motion::Right, 99, (12, 0)),
        ];
        for (nth, (motion, times, wanted)) in goes.into_iter().enumerate() {
            joined.go(motion, times);
            assert_eq!(
                stood(&joined).0,
                wanted,
                "step {nth}, {motion:?} {times} times, went elsewhere"
            );
        }
        // The keys the cell's again, its own cursor is where it was.
        joined.stand(false);
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        assert_eq!(joined.draw(&mut frame), rests);
    }

    /// Three screens of six lines, which fill the six rows and wrap
    /// none, as a shell's printf is told them.
    const ENDS: [&str; 3] = [
        "one two three\\nfour five\\n\\nseven\\n  indented words here\\nx",
        "ab\\n\\n   long one here\\nx\\n\\ny",
        "a\\nbb\\nccc\\ndddd\\neeeee\\nffffff",
    ];

    /// Where Neovim 0.12.6's cursor went on them from every square,
    /// an empty line between two screens' asks, each said as its
    /// line and column, the keys typed and the line and column gone
    /// to, lines from one and columns from none: `$` alone and with
    /// a count, counts past what the screen holds, and `j`, `k`,
    /// `h` and `l` after them.
    const LINE_ENDS: &str = include_str!("cell.neovim.txt");

    /// Where its cursor went on them from every square by `+`, `-`
    /// and `_`, said the same way: each alone and after a count of
    /// 2, 3 and 9, with `j` or `k` after some and `$` before some.
    const FIRSTS: &str = include_str!("cell.firsts.neovim.txt");

    /// Where its cursor went on them from every square by `|`, said
    /// the same way: alone and after counts from 1 to 99, with `j`,
    /// `k`, `h`, `l` and `$` about some.
    const COLUMNS: &str = include_str!("cell.columns.neovim.txt");

    /// What it had selected on them after `gv`, typed from every
    /// square after a selection made there by `v` or `V` had ended by
    /// Escape or by `y`, and over one being made, with `j` or `k`
    /// after some for the column it keeps: an ask's `x` is
    /// Escape and its `g` is `gv`, and its answer the mode Neovim
    /// was then in, where the area began and where the cursor was,
    /// either of them on a line's break where Neovim's stood there.
    const AGAINS: &str = include_str!("cell.reselects.neovim.txt");

    /// Where its Visual cursor stood on them, a line's break
    /// included, and what `y` then took, from every square: after
    /// `v` or `V` and `$`, `l`, `h`, `j`, `k`, `|`, `+`, `-`, `_`,
    /// `G`, `o`, words, paragraphs, Escape and `gv`. An answer is
    /// the mode, where the area began, where the cursor was, what
    /// `y` took (a blank as `_`, a line's end as `$`) and where the
    /// cursor was after it.
    const BREAKS: &str = include_str!("cell.breaks.neovim.txt");

    /// Goes as the keys of an ask go, a count before a key being
    /// how many times over.
    fn typed(joined: &Joined, keys: &str) {
        let mut times = 0;
        for key in keys.chars() {
            if let Some(digit) = key.to_digit(10) {
                times = times * 10 + digit;
                continue;
            }
            let motion = match key {
                '$' => Motion::LineEnd,
                '+' => Motion::FirstBelow,
                '-' => Motion::FirstAbove,
                '_' => Motion::FirstHere,
                '|' => Motion::Column,
                'j' => Motion::Down,
                'k' => Motion::Up,
                'h' => Motion::Left,
                'l' => Motion::Right,
                'w' => Motion::WordOn,
                'b' => Motion::WordBack,
                'e' => Motion::WordEnd,
                '^' => Motion::LineFirst,
                '}' => Motion::ParagraphOn,
                '{' => Motion::ParagraphBack,
                'G' => {
                    joined.scroll(Move::Bottom);
                    continue;
                }
                'v' | 'V' | 'o' | 'x' | 'y' | 'g' => {
                    selecting(joined, key);
                    continue;
                }
                other => panic!("an ask types {other}"),
            };
            joined.go(motion, times.max(1));
            times = 0;
        }
    }

    /// Does what the window does at a key of an ask that selects:
    /// `x` is Escape and `g` is `g v`. What `y` leaves lit is put
    /// out, as it is once its moment has passed.
    fn selecting(joined: &Joined, key: char) {
        match key {
            'v' => joined.select(Span::Letters),
            'V' => joined.select(Span::Lines),
            'o' => joined.other_end(),
            'x' => joined.unselect(),
            'y' => {
                joined.yanked().expect("a selection to yank");
                joined.unselect();
            }
            _ => drop(joined.again()),
        }
    }

    /// Where the window's own cursor stands, as an answer says it.
    fn went(joined: &Joined) -> String {
        let went = joined.screen.lock().vi_mode_cursor.point;
        format!("{},{}", went.line.0 + 1, went.column.0)
    }

    /// What's selected, as an answer says it: Vim's letter for the
    /// mode, `n` with nothing selected, then where it began and where
    /// the cursor stands.
    fn area(joined: &Joined) -> String {
        let kind = joined.screen.lock().selection.as_ref().map(|held| held.ty);
        let mode = match kind {
            None => 'n',
            Some(alacritty_terminal::selection::SelectionType::Lines) => 'V',
            Some(_) => 'v',
        };
        let stands = went(joined);
        joined.other_end();
        let began = went(joined);
        joined.other_end();
        format!("{mode};{began};{stands}")
    }

    /// What's selected, said so and ended, for the next ask to begin.
    fn reselected(joined: &Joined) -> String {
        let area = area(joined);
        joined.unselect();
        area
    }

    /// How many asks each of those screens answered, the cursor
    /// having gone on every one where Neovim's went.
    fn gone_as_neovim_s(answers: &str) -> Vec<usize> {
        answered_as_neovim_s(answers, went)
    }

    /// How many asks each of those screens answered, what `says`
    /// says of the screen after each being what Neovim answered.
    fn answered_as_neovim_s(answers: &str, says: fn(&Joined) -> String) -> Vec<usize> {
        let mut read = Vec::new();
        for (lines, asks) in ENDS.iter().zip(answers.split("\n\n")) {
            let last = lines.rsplit("\\n").next().unwrap_or_default();
            let (joined, _, _) = shown(&format!("printf '{lines}'; sleep 30"), last);
            awaits(&joined, "its last line isn't drawn", |joined| {
                row(joined, 5) == last
            });
            joined.stand(true);
            let asks: Vec<&str> = asks.split_whitespace().collect();
            let mut differ = Vec::new();
            for ask in &asks {
                let (from, keys) = ask.split_once(';').expect("where it is asked from");
                let (keys, to) = keys.split_once('=').expect("where Neovim's went");
                let (line, column) = from.split_once(',').expect("a line and a column");
                let line: u16 = line.parse().expect("a line");
                joined.point(column.parse().expect("a column"), line - 1);
                typed(&joined, keys);
                let went = says(&joined);
                if went != to {
                    differ.push(format!("{ask} went to {went}"));
                }
            }
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
            read.push(asks.len());
        }
        read
    }

    #[test]
    fn a_count_before_a_line_s_end_and_j_and_k_after_it_go_where_neovim_s_go() {
        assert_eq!(gone_as_neovim_s(LINE_ENDS), [900, 396, 378]);
    }

    #[test]
    fn plus_minus_and_underscore_go_to_the_first_letter_neovim_s_go_to() {
        assert_eq!(gone_as_neovim_s(FIRSTS), [1000, 440, 420]);
    }

    #[test]
    fn a_bar_goes_to_the_column_neovim_s_goes_to_and_j_and_k_keep_it_after() {
        assert_eq!(gone_as_neovim_s(COLUMNS), [900, 396, 378]);
    }

    /// What's selected and what `y` then takes of it, as an answer
    /// says them: what's selected as `area` says it, then what's
    /// copied, a blank as `_` and a line's end as `$`, and where the
    /// cursor is left. Nothing is copied with nothing selected.
    fn broke(joined: &Joined) -> String {
        let area = area(joined);
        let took = joined.yanked().map_or(String::new(), |(text, _)| text);
        let took = took.replace(' ', "_").replace('\n', "$");
        joined.unselect();
        format!("{area};{took};{}", went(joined))
    }

    #[test]
    fn the_cursor_stands_on_a_line_s_break_while_selecting_where_neovim_s_does() {
        assert_eq!(answered_as_neovim_s(BREAKS, broke), [5500, 2420, 2310]);
    }

    #[test]
    fn a_row_whose_letters_reach_the_window_s_edge_has_no_square_for_a_break() {
        let full = "0123456789".repeat(4);
        let short = &full[..39];
        let (joined, _, _) = shown(&format!("printf '{full}\\n{short}\\nend'; sleep 30"), "end");
        joined.stand(true);
        let took = |joined: &Joined| {
            let took = joined.yanked().map(|(text, _)| text);
            joined.unselect();
            took
        };
        // No square is past the fortieth letter: `$` and `l` stay on
        // it, and with no break to stand on the line's end isn't taken.
        joined.point(0, 0);
        typed(&joined, "v$l");
        assert_eq!(went(&joined), "1,39");
        assert_eq!(took(&joined), Some(full.clone()));
        // One letter short, the break is the row's last square, and
        // the line's end is taken once.
        joined.point(0, 1);
        typed(&joined, "v$l");
        assert_eq!(went(&joined), "2,39");
        assert_eq!(took(&joined), Some(format!("{short}\n")));
        // k keeps to the end over both, and Escape leaves the cursor
        // where it is, on a letter already.
        joined.point(0, 2);
        typed(&joined, "v$k");
        assert_eq!(went(&joined), "2,39");
        typed(&joined, "k");
        assert_eq!(went(&joined), "1,39");
        joined.unselect();
        assert_eq!(went(&joined), "1,39", "Normal's cursor on its last letter");
    }

    #[test]
    fn a_selection_the_cell_drew_over_leaves_the_cursor_no_break_to_stand_on() {
        let (joined, _, _) = shown("printf 'one two\\nend'; sleep 30", "end");
        joined.stand(true);
        joined.point(0, 0);
        joined.select(Span::Letters);
        // The screen holds it no more, and the window hasn't heard
        // so yet: the cursor is Normal's already.
        joined.screen.lock().selection = None;
        joined.go(Motion::LineEnd, 1);
        assert_eq!(went(&joined), "1,6", "on the line's last letter");
    }

    #[test]
    fn g_v_selects_again_what_neovim_s_selects_again_from_every_square() {
        assert_eq!(answered_as_neovim_s(AGAINS, reselected), [1500, 660, 630]);
    }

    /// A cell that says sixty lines and `end`, and told to go on
    /// says twenty more and `more`.
    pub(super) const GOES_ON: &str = "stty -echo; lines() { i=$1; while [ $i -le $2 ]; do echo \
                                      line $i; i=$((i+1)); done; }; lines 1 60; printf end; \
                                      read -r go; lines 61 80; printf more; sleep 30";

    #[test]
    fn g_v_finds_what_was_selected_on_the_lines_a_cell_that_went_on_took_up_the_screen() {
        let (joined, _, _) = shown_in(GOES_ON, "end", TALL);
        joined.stand(true);
        assert_eq!(joined.again(), Err("nothing selected here yet"));
        joined.go(Motion::Up, 4);
        joined.select(Span::Lines);
        joined.go(Motion::Up, 2);
        assert_eq!(stood(&joined).1, "line 55");
        // The keys go to the cell, the selection ending with them,
        // and come back once the cell has gone on.
        joined.stand(false);
        told_until(&joined, "more");
        joined.stand(true);
        assert_eq!(stood(&joined).1, "more");
        let held = |joined: &Joined| (stood(joined).1, joined.picked());
        let three = ("line 55".to_owned(), Some(Picked::Lines(3)));
        assert_eq!(joined.again(), Ok(Span::Lines));
        assert_eq!(held(&joined), three, "from the cell's newest");
        // Over one he's making, that one and the last change places.
        joined.go(Motion::Down, 1);
        let two = ("line 56".to_owned(), Some(Picked::Lines(2)));
        assert_eq!(held(&joined), two, "after j");
        assert_eq!(joined.again(), Ok(Span::Lines));
        assert_eq!(held(&joined), three, "over the one being made");
        assert_eq!(joined.again(), Ok(Span::Lines));
        assert_eq!(held(&joined), two, "and over that one");
        let (text, _) = joined.yanked().expect("a selection to yank");
        assert_eq!(text, "line 56\nline 57\n");
        // What a copy leaves lit is none to select again, and neither
        // is what `y` takes with nothing selected, lit still or not.
        joined.unselect();
        joined.go(Motion::Down, 9);
        joined.operated(Taken::Lines, 1).expect("a line to yank");
        assert_eq!(joined.again(), Ok(Span::Lines));
        assert_eq!(held(&joined), two, "after y y");
        assert_eq!(joined.again(), Ok(Span::Lines));
        assert_eq!(held(&joined), two, "over the one it made again");
    }

    #[test]
    fn g_v_says_why_where_what_was_selected_isn_t_there_to_select_again() {
        let script = "stty -echo; printf 'one\\ntwo\\nend'; read -r go; \
                      printf '\\033[1;1Hnew\\033[3;1Hdone'; sleep 30";
        let (mut joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.select(Span::Letters);
        joined.go(Motion::Down, 1);
        joined.unselect();
        // The cell draws over a row of it.
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell never drew again", |joined| {
            row(joined, 2) == "done"
        });
        let gone = Err("what was selected is no longer on the screen");
        assert_eq!(joined.again(), gone);
        assert!(!joined.selects(), "it selected something all the same");
        // One he's making stays as it is.
        joined.select(Span::Lines);
        assert_eq!(joined.again(), gone);
        assert_eq!(joined.picked(), Some(Picked::Lines(1)));
        // One the screen itself took away is none to keep in place
        // of the last, whatever is lit after it.
        joined.screen.lock().selection = None;
        joined.operated(Taken::Lines, 1).expect("a line to yank");
        joined.unselect();
        assert_eq!(joined.again(), gone, "the yank's lines were kept");
        // And a window of another size wraps its lines anew: no row
        // reads as it did, and nothing is kept to look for.
        joined.select(Span::Lines);
        joined.unselect();
        assert_eq!(joined.again(), Ok(Span::Lines));
        joined.unselect();
        joined.resize(Size {
            columns: 30,
            ..SIZE
        });
        assert_eq!(joined.again(), Err("nothing selected here yet"));
    }

    // A column is counted along the whole line, over the rows the
    // screen wrapped it across, and past its last letter is that
    // letter; j and k then keep the square of the row it came to,
    // or each line's end where it stopped short of a column the
    // screen is too narrow to have.
    #[test]
    fn a_bar_counts_its_column_over_the_rows_a_line_wraps_across() {
        let long = "a".repeat(usize::from(SIZE.columns) + 4);
        let lines =
            format!("abcdefghijklmnopqrs\\nthe second is longer\\n{long} end\\nlast one here");
        let script = format!("printf '{lines}'; sleep 30");
        let (joined, _, _) = shown(&script, "last one here");
        joined.stand(true);
        joined.point(3, 2);
        joined.go(Motion::Column, 43);
        assert_eq!(stood(&joined).0, (2, 3), "onto its second row");
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined).0, (2, 4), "j keeps that row's square");
        joined.point(1, 3);
        joined.go(Motion::Column, 2);
        assert_eq!(stood(&joined).0, (1, 2), "from the second row to the first");
        joined.go(Motion::Column, 99);
        assert_eq!(stood(&joined).0, (7, 3), "past its end, its last letter");
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined).0, (12, 4), "j to the end of the next");
        joined.go(Motion::Up, 4);
        assert_eq!(stood(&joined).0, (18, 0), "and k to each row's end");
        // The first line's last letter is on the column the count
        // leaves over the screen's width, and isn't the square asked.
        joined.go(Motion::Column, 99);
        joined.go(Motion::Down, 1);
        assert_eq!(
            stood(&joined).0,
            (19, 1),
            "j kept a column it never reached"
        );
    }

    // Neovim counts a line once however its window wraps it, and so
    // do `+`, `-` and `_` here, which go to its first letter on
    // whichever of its rows that is.
    #[test]
    fn plus_minus_and_underscore_count_a_line_the_screen_wrapped_once() {
        let long = "a".repeat(usize::from(SIZE.columns) + 4);
        let script = format!("printf 'a\\nb\\ntop\\n  {long}\\nlast'; sleep 30");
        let (joined, _, _) = shown(&script, "last");
        joined.stand(true);
        joined.point(0, 2);
        joined.go(Motion::FirstBelow, 1);
        assert_eq!(stood(&joined).0, (2, 3), "onto the wrapped line");
        joined.go(Motion::FirstBelow, 1);
        assert_eq!(stood(&joined).0, (0, 5), "over both its rows");
        joined.go(Motion::FirstAbove, 1);
        assert_eq!(stood(&joined).0, (2, 3), "back up onto it");
        joined.point(3, 4);
        joined.go(Motion::FirstHere, 1);
        assert_eq!(stood(&joined).0, (2, 3), "from its second row");
        joined.point(3, 4);
        joined.go(Motion::FirstAbove, 1);
        assert_eq!(stood(&joined).0, (0, 2), "up from its second row");
        joined.go(Motion::FirstHere, 3);
        assert_eq!(stood(&joined).0, (0, 5), "two lines under the first");
        // With none under it the cursor stays, and k after it keeps
        // the column as after any key that went nowhere.
        joined.go(Motion::Right, 2);
        joined.go(Motion::FirstBelow, 1);
        assert_eq!(stood(&joined).0, (2, 5), "with no line under it");
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).0, (2, 4), "k after it");
    }

    // A closed fold is one line to them, and none of them opens
    // it, as going up or down a line opens none in Vim.
    #[test]
    fn plus_and_minus_go_over_a_closed_fold_as_one_line_and_open_none() {
        let joined = on_the_first_run_closed();
        joined.go(Motion::FirstHere, 1);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()), "_ on its row");
        joined.go(Motion::FirstBelow, 1);
        assert_eq!(stood(&joined), ((0, 2), "two".into()), "from its row");
        joined.go(Motion::FirstAbove, 2);
        assert_eq!(stood(&joined), ((0, 0), "one".into()), "up over it");
        joined.go(Motion::FirstBelow, 2);
        assert_eq!(stood(&joined), ((0, 2), "two".into()), "down over it");
        joined.go(Motion::FirstAbove, 1);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()), "up onto it");
        // Onto it from under, the cursor is on its first line: the
        // box that line is in is where the run opens to.
        assert!(joined.fold(Fold::Open), "a closed run was no fold to open");
        assert_eq!(stood(&joined), ((0, 1), FIRST.into()), "on its first box");
    }

    // `|` goes along the line a closed fold begins with and leaves
    // it closed, as Vim's does, where `l` and `$` open it.
    #[test]
    fn a_bar_on_a_closed_fold_goes_along_its_first_line_and_leaves_it_closed() {
        let joined = on_the_first_run_closed();
        joined.go(Motion::Column, 3);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()), "| opened it");
        let along = joined.screen.lock().vi_mode_cursor.point.column.0;
        assert_eq!(along, 2, "| on a closed fold went nowhere along its line");
        joined.go(Motion::Right, 1);
        assert_ne!(stood(&joined).1, CLOSED, "l left it closed");
    }

    // Neovim counts a line once however its window wraps it, and so
    // does a count before `$` here, where j and k go by the rows.
    #[test]
    fn a_count_before_a_line_s_end_counts_a_line_the_screen_wrapped_once() {
        let long = "a".repeat(usize::from(SIZE.columns) + 4);
        let script = format!("printf 'top\\n{long} end\\nlast'; sleep 30");
        let (joined, _, _) = shown(&script, "last");
        joined.stand(true);
        joined.point(0, 0);
        joined.go(Motion::LineEnd, 2);
        assert_eq!(stood(&joined).0, (7, 2), "the wrapped line's own end");
        joined.point(0, 0);
        joined.go(Motion::LineEnd, 3);
        assert_eq!(stood(&joined).0, (3, 3), "the line under the wrapped one");
        joined.point(5, 1);
        joined.go(Motion::LineEnd, 2);
        assert_eq!(
            stood(&joined).0,
            (3, 3),
            "from the wrapped line's first row"
        );
        // And k after it keeps to the end of each row it goes by.
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).0, (7, 2), "up a row");
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).0, (39, 1), "up another");
    }

    // A closed fold is one line to Vim's count before `$`, and one
    // the cursor ends in is opened, as by any key along a line.
    #[test]
    fn a_count_before_a_line_s_end_goes_over_a_closed_fold_as_one_line() {
        let joined = on_the_first_run_closed();
        joined.go(Motion::LineEnd, 2);
        assert_eq!(stood(&joined), ((2, 2), "two".into()), "from its row");
        assert_eq!(read(&joined)[1], CLOSED, "the fold it left was opened");
        joined.go(Motion::Up, 2);
        assert_eq!(stood(&joined), ((2, 0), "one".into()), "k to each end");
        joined.go(Motion::LineEnd, 3);
        assert_eq!(stood(&joined), ((2, 2), "two".into()), "from over it");
        assert_eq!(read(&joined)[1], CLOSED, "the fold gone over was opened");
        joined.go(Motion::Up, 2);
        joined.go(Motion::LineEnd, 2);
        assert_eq!(stood(&joined), ((9, 1), "$ ran this".into()), "into it");
    }

    #[test]
    fn the_paragraph_keys_go_to_the_lines_that_hold_nothing_as_vim_s_do() {
        let script = "printf 'one\\ntwo\\n\\nfour\\n\\nsix end'; sleep 30";
        let (joined, _, _) = shown(script, "six end");
        joined.stand(true);
        let goes = [
            // Back, to the line that holds nothing before, and from
            // the first paragraph to the first line's start.
            (Motion::ParagraphBack, 1, (0, 4)),
            (Motion::ParagraphBack, 1, (0, 2)),
            (Motion::ParagraphBack, 1, (0, 0)),
            (Motion::ParagraphBack, 1, (0, 0)),
            // On, to the next that holds nothing, and from the last
            // paragraph to the last line's last letter.
            (Motion::ParagraphOn, 1, (0, 2)),
            (Motion::ParagraphOn, 1, (0, 4)),
            (Motion::ParagraphOn, 1, (6, 5)),
            (Motion::ParagraphOn, 1, (6, 5)),
            // A count is so many paragraphs, an end the last of them.
            (Motion::ParagraphBack, 2, (0, 2)),
            (Motion::ParagraphOn, 2, (6, 5)),
            (Motion::ParagraphBack, 3, (0, 0)),
            // Asked more than there are, Vim's cursor stays where it
            // is, and so does this.
            (Motion::ParagraphOn, 2, (0, 4)),
            (Motion::ParagraphBack, 3, (0, 4)),
            (Motion::ParagraphBack, 2, (0, 0)),
            (Motion::ParagraphOn, 4, (0, 0)),
            (Motion::ParagraphOn, 3, (6, 5)),
            (Motion::ParagraphBack, 9, (6, 5)),
        ];
        for (nth, (motion, times, wanted)) in goes.into_iter().enumerate() {
            joined.go(motion, times);
            assert_eq!(
                stood(&joined).0,
                wanted,
                "step {nth}, {motion:?} {times} times, went elsewhere"
            );
        }
    }

    #[test]
    fn lines_that_hold_nothing_one_under_another_end_one_paragraph() {
        let (joined, _, _) = shown("printf 'a\\n\\n\\nb c'; sleep 30", "b c");
        joined.stand(true);
        let goes = [
            (Motion::ParagraphBack, 1, (0, 2)),
            // From a line that holds nothing, those like it beside it
            // are gone over to the paragraph beyond and its end.
            (Motion::ParagraphBack, 1, (0, 0)),
            (Motion::ParagraphOn, 1, (0, 1)),
            (Motion::ParagraphOn, 1, (0, 4)),
            // The rows under the last letter hold nothing: the last
            // is the screen's last line, which ends where it starts.
            (Motion::ParagraphOn, 1, (0, 5)),
            (Motion::ParagraphBack, 1, (0, 2)),
        ];
        for (nth, (motion, times, wanted)) in goes.into_iter().enumerate() {
            joined.go(motion, times);
            assert_eq!(
                stood(&joined).0,
                wanted,
                "step {nth}, {motion:?} {times} times, went elsewhere"
            );
        }
        // The column a run of j and k wanted is forgotten at one.
        joined.go(Motion::Down, 1);
        joined.go(Motion::LineEnd, 1);
        joined.go(Motion::Up, 1);
        joined.go(Motion::ParagraphOn, 1);
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).0, (0, 3), "a column outlived a paragraph");
    }

    #[test]
    fn the_word_keys_stop_where_vim_s_stop_and_the_big_ones_at_blanks_alone() {
        let (joined, _, _) = shown("printf 'a == b.c->d  e_1'; sleep 30", "e_1");
        joined.stand(true);
        let goes = [
            (Motion::LineStart, 1, 0),
            // A run of marks is one word, not a word for each mark.
            (Motion::WordOn, 2, 5),
            (Motion::WordOn, 1, 6),
            (Motion::BigWordOn, 1, 13),
            (Motion::BigWordBack, 2, 2),
            (Motion::BigWordEnd, 1, 3),
            (Motion::BigWordEnd, 1, 10),
            (Motion::WordBack, 1, 8),
            (Motion::WordEnd, 2, 10),
            // Back to the end of the word before, as Vim's `ge`
            // goes, a run of marks being a word, and `gE` to the end
            // before a blank.
            (Motion::WordEndBack, 1, 9),
            (Motion::WordEndBack, 2, 6),
            (Motion::BigWordEndBack, 1, 3),
            (Motion::BigWordEndBack, 3, 0),
        ];
        for (nth, (motion, times, column)) in goes.into_iter().enumerate() {
            joined.go(motion, times);
            assert_eq!(
                stood(&joined).0,
                (column, 0),
                "step {nth}, {motion:?} {times} times, went elsewhere"
            );
        }
    }

    #[test]
    fn a_square_pointed_at_takes_the_window_s_cursor_as_a_click_takes_his_editor_s() {
        let script = "printf 'one two\\nthree\\n\\nfour five six'; sleep 30";
        let (joined, _, _) = shown(script, "six");
        joined.stand(true);
        // A letter of a line, a square past a line's end, which is
        // its last letter's, and a line that holds nothing.
        for ((column, row), stands, words) in [
            ((4, 0), (4, 0), "one two"),
            ((30, 1), (4, 1), "three"),
            ((7, 2), (0, 2), ""),
            ((12, 3), (12, 3), "four five six"),
        ] {
            joined.point(column, row);
            let stood = stood(&joined);
            assert_eq!(stood, (stands, words.to_owned()), "at {column}, {row}");
        }
        // It's his cursor from then on, as after a key: the window
        // saying again that the keys are its own leaves it there.
        joined.stand(true);
        assert_eq!(stood(&joined).0, (12, 3), "it went back to the cell's");
        // The column j and k keep is the one pointed at, not one a
        // run of them wanted before.
        joined.go(Motion::Up, 2);
        joined.point(6, 0);
        joined.go(Motion::Down, 3);
        assert_eq!(stood(&joined).0, (6, 3), "j went by a column of before");
    }

    #[test]
    fn a_row_pointed_at_near_the_view_s_edge_is_gone_to_as_a_key_goes_to_it() {
        let script = "i=1; while [ $i -le 9 ]; do echo line $i; i=$((i+1)); done; \
             printf 'last words'; sleep 30";
        let (joined, _, _) = shown(script, "last words");
        joined.stand(true);
        // The first row shown has lines over it: the view brings his
        // editor's margin of them, as it does after a key.
        assert_eq!(row(&joined, 0), "line 5");
        joined.point(3, 0);
        assert_eq!(stood(&joined), ((3, 2), "line 5".to_owned()));
    }

    #[test]
    fn a_closed_fold_pointed_at_takes_the_cursor_to_its_first_line_s_start() {
        let joined = on_the_first_run_closed();
        let closed = read(&joined);
        // The fold closed leaves rows of nothing under the last line:
        // one of those pointed at is that line.
        assert_eq!(closed[3..], ["$ last", "", ""], "no row is left empty");
        joined.point(3, 5);
        assert_eq!(stood(&joined), ((3, 3), "$ last".to_owned()));
        let fold = closed.iter().position(|row| row == CLOSED);
        let fold = u16::try_from(fold.expect("the run is closed")).expect("a row");
        // From another line, so the fold's row is come to by the click.
        joined.point(2, fold + 1);
        assert_ne!(stood(&joined).0.1, fold, "the cursor is on the fold still");
        joined.point(9, fold);
        assert_eq!(stood(&joined), ((0, fold), CLOSED.to_owned()));
        assert!(joined.fold(Fold::OpenAll), "no fold was there to open");
        let ((column, _), words) = stood(&joined);
        assert_eq!((column, words.as_str()), (0, "$ ran this"), "once opened");
    }

    #[test]
    fn a_line_the_screen_wrapped_ends_at_its_last_row_s_last_letter() {
        let long = "a".repeat(usize::from(SIZE.columns) + 4);
        let script = format!("printf 'top\\n{long} end'; sleep 30");
        let (joined, _, _) = shown(&script, " end");
        joined.stand(true);
        joined.go(Motion::Up, 1);
        joined.go(Motion::LineEnd, 1);
        assert_eq!(
            stood(&joined).0,
            (7, 2),
            "the end of the row isn't the line's"
        );
        joined.go(Motion::LineStart, 1);
        assert_eq!(stood(&joined).0, (0, 1), "the row's start isn't the line's");
        // Where the row it wrapped onto holds nothing, the line ends
        // at the last letter of the row before.
        let full = "a".repeat(usize::from(SIZE.columns));
        let script = format!("printf 'top\\n{full}   '; sleep 30");
        let (joined, _, _) = shown(&script, &full);
        awaits(&joined, "the spaces after the letters", |joined| {
            stood(joined).0 == (3, 2)
        });
        joined.stand(true);
        joined.go(Motion::LineEnd, 1);
        assert_eq!(
            stood(&joined).0,
            (39, 1),
            "a row of nothing was taken for the line"
        );
    }

    #[test]
    fn a_line_s_end_on_a_row_below_what_s_shown_brings_the_view_to_it() {
        // A line of five rows, the cursor the cell's on its last.
        let long = "a".repeat(usize::from(SIZE.columns) * 4 + 4);
        let script = format!(
            "i=1; while [ $i -le 9 ]; do echo line $i; i=$((i+1)); done; \
             printf '{long} end'; sleep 30"
        );
        let (joined, _, _) = shown(&script, " end");
        joined.stand(true);
        // On its first row the margin over the cursor has taken the
        // view a row back, and the line's last row is under it.
        joined.go(Motion::Up, 4);
        assert_eq!((stood(&joined).0, joined.back()), ((8, 2), 1));
        joined.go(Motion::LineEnd, 1);
        assert_eq!(
            (stood(&joined).0, joined.back()),
            ((7, 5), 0),
            "the line's end was left out of sight"
        );
    }

    #[test]
    fn an_outline_s_rows_are_counted_from_the_first_kept_and_z_t_leaves_his_margin_over_one() {
        // Thirty rows on a screen of twelve: eighteen scrolled off.
        let script = "i=1; while [ $i -le 29 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        let (parts, stands) = joined.outline();
        let whole = parts.first().expect("the screen holds a part");
        assert_eq!((parts.len(), whole.says.as_str()), (1, "line 1"));
        assert_eq!((whole.down, whole.rows), (0, 30));
        assert_eq!(stands, 29, "the cell's cursor is on its last row");
        // A row far over the view is gone to as his editor goes to
        // one: in the middle, or as near it as the first row kept
        // lets it be.
        joined.goes_to(2);
        let mut frame = Frame::new(TALL.columns, TALL.rows);
        let caret = joined.draw(&mut frame).expect("the window's own cursor");
        assert_eq!(frame.row_text(0), "line 1", "the view went past the row");
        assert_eq!((caret.column, caret.row), (0, 2));
        assert_eq!(joined.outline().1, 2, "and the cursor is on it");
        // One a little under the view is gone after by the least
        // that keeps his margin under it.
        joined.goes_to(14);
        let caret = joined.draw(&mut frame).expect("the window's own cursor");
        assert_eq!(frame.row_text(0), "line 8", "the view went elsewhere");
        assert_eq!((caret.column, caret.row), (0, 7));
        joined.scroll(Move::Put(Put::Top));
        let caret = joined.draw(&mut frame).expect("the window's own cursor");
        assert_eq!(frame.row_text(0), "line 11", "z t left the row elsewhere");
        assert_eq!((caret.column, caret.row), (0, 4));
        assert_eq!(joined.outline().1, 14, "z t moved the cursor off its line");
    }

    #[test]
    fn a_counted_k_far_over_the_view_brings_its_line_to_the_middle_row() {
        // Sixty-one rows on a screen of twelve.
        let script = "i=1; while [ $i -le 60 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        // The screen's own motion takes the view a row at a time, which
        // would leave the line his margin under the first row. His
        // editor's window looks once, from where it showed, and puts
        // a line that far over it in the middle.
        joined.go(Motion::Up, 30);
        let (at, says) = stood(&joined);
        assert_eq!(
            (at, says.as_str(), joined.back()),
            ((3, 5), "line 31", 24),
            "thirty k left the line or the view elsewhere"
        );
    }

    #[test]
    fn capital_h_m_and_l_go_to_rows_of_the_view_in_the_cursor_s_column_and_select_on() {
        // Sixty-one rows on a screen of twelve, shown from line 26.
        let script = "i=1; while [ $i -le 60 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 30);
        let after = |what: &str, at: (u16, u16), line: &str| {
            let ((stands, says), back) = (stood(&joined), joined.back());
            assert_eq!(
                (stands, says.as_str(), back),
                (at, line, 24),
                "after {what}"
            );
        };
        after("thirty k", (3, 5), "line 31");
        // His margin of four rows is kept from the view's first row
        // and its last, the view stays, and the cursor keeps its
        // column, as his editor's does with `startofline` off.
        joined.scroll(Move::Onto(Put::Top, 1));
        after("H", (3, 4), "line 30");
        joined.scroll(Move::Onto(Put::Bottom, 1));
        after("L", (3, 7), "line 33");
        joined.scroll(Move::Onto(Put::Top, 6));
        after("6H", (3, 5), "line 31");
        joined.scroll(Move::Onto(Put::Bottom, 6));
        after("6L", (3, 6), "line 32");
        // While he selects, the selection goes to the row with it.
        joined.select(Span::Lines);
        joined.scroll(Move::Onto(Put::Middle, 1));
        after("M", (3, 5), "line 31");
        let (text, picked) = joined.yanked().expect("a selection to yank");
        assert_eq!(
            (text.as_str(), picked),
            ("line 31\nline 32\n", Picked::Lines(2)),
            "M took no selection with it"
        );
    }

    #[test]
    fn g_and_g_g_go_to_an_end_or_the_line_a_count_names_in_the_cursor_s_column() {
        // Sixty-one rows on a screen of twelve, shown from line 26.
        let script = "i=1; while [ $i -le 60 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 30);
        let after = |what: &str, at: (u16, u16), line: &str, back: usize| {
            let ((stands, says), shows) = (stood(&joined), joined.back());
            assert_eq!(
                (stands, says.as_str(), shows),
                (at, line, back),
                "after {what}"
            );
        };
        after("thirty k", (3, 5), "line 31", 24);
        // A count names a line from the oldest the screen keeps. The
        // cursor keeps its column, as his editor's does with
        // `startofline` off, and the view goes after it as after any
        // jump: a line far off is put in its middle.
        joined.scroll(Move::Line(9));
        after("9G", (3, 5), "line 9", 46);
        // One shown with his margin moves no view.
        joined.scroll(Move::Line(10));
        after("10G", (3, 6), "line 10", 46);
        // A line shorter than the column has the cursor on its last
        // letter, and a longer one after gives the column back.
        joined.go(Motion::LineEnd, 1);
        joined.scroll(Move::Line(5));
        after("5G", (5, 4), "line 5", 49);
        joined.scroll(Move::Line(12));
        after("12G", (6, 7), "line 12", 45);
        // Past the last line it's the last, as G alone, and the ends
        // keep the column as a counted line does.
        joined.scroll(Move::Line(99));
        after("99G", (2, 11), "end", 0);
        joined.scroll(Move::Top);
        after("g g", (5, 0), "line 1", 49);
        joined.scroll(Move::Bottom);
        after("G", (2, 11), "end", 0);
        // A selection's end goes with the cursor, which after `$`
        // stands on the line's break while he selects.
        joined.select(Span::Lines);
        joined.scroll(Move::Line(59));
        after("59G selecting", (7, 9), "line 59", 0);
        assert_eq!(joined.picked(), Some(Picked::Lines(3)), "V then 59G");
    }

    #[test]
    fn o_goes_to_the_selection_s_other_end_the_view_after_it_and_the_keys_move_that_end() {
        let script = "i=1; while [ $i -le 60 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 30);
        let after = |what: &str, line: &str, back: usize| {
            assert_eq!(
                (stood(&joined).1.as_str(), joined.back()),
                (line, back),
                "after {what}"
            );
        };
        // With nothing selected it moves nothing.
        joined.other_end();
        after("o with nothing selected", "line 31", 24);
        joined.select(Span::Lines);
        joined.go(Motion::Down, 20);
        after("twenty j", "line 51", 4);
        // Where it began is off the view by then, which goes after
        // the cursor as it does after a yank: that line in the middle.
        joined.other_end();
        after("o", "line 31", 24);
        assert_eq!(
            joined.picked(),
            Some(Picked::Lines(21)),
            "o changed what's held"
        );
        // The keys then move the end they hadn't.
        joined.go(Motion::Up, 1);
        assert_eq!(joined.picked(), Some(Picked::Lines(22)), "k after o");
        joined.other_end();
        after("o again", "line 51", 4);
        let (text, picked) = joined.yanked().expect("a selection to yank");
        assert_eq!(picked, Picked::Lines(22), "the yank's own count");
        assert!(
            text.starts_with("line 30\n") && text.ends_with("line 51\n"),
            "the yank copied {text:?}"
        );
    }

    #[test]
    fn o_lets_go_of_the_column_a_run_of_j_and_k_kept_as_vim_s_does() {
        let script = "printf 'abcdef\\nabc\\nabcdef\\nend'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 3);
        joined.go(Motion::LineEnd, 1);
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined), ((2, 1), "abc".to_owned()), "after j");
        // The longer line's column is wanted still, until `o`: the
        // cursor stays on the one line selected, and `j` then keeps
        // the column it's in.
        joined.select(Span::Lines);
        joined.other_end();
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined), ((2, 2), "abcdef".to_owned()), "j after o");
    }

    /// What a selection begun so many letters into the screen's first
    /// line copies once an object is taken into it, `times` over, and
    /// the square the cursor went to before the copy.
    fn taken(
        joined: &Joined,
        (letters, span): (u32, Span),
        (around, word): (bool, Word),
        times: u32,
    ) -> (u16, String) {
        let of = Of::Word(word);
        let (took, went, text) = taken_of(joined, (letters, span), Object { around, of }, times);
        assert!(took, "a word wasn't there to take");
        (went, text)
    }

    /// The same of any object: whether the screen held one to take,
    /// the cursor's square after, and what the selection then copies.
    fn taken_of(
        joined: &Joined,
        (letters, span): (u32, Span),
        object: Object,
        times: u32,
    ) -> (bool, u16, String) {
        joined.unselect();
        joined.go(Motion::Up, 9);
        joined.go(Motion::LineStart, 1);
        (0..letters).for_each(|_| joined.go(Motion::Right, 1));
        joined.select(span);
        let took = joined.object(object, times).is_some();
        let ((went, _), _) = stood(joined);
        let (text, _) = joined.yanked().expect("a selection to yank");
        (took, went, text)
    }

    #[test]
    fn iw_and_aw_take_the_word_under_the_cursor_into_a_selection_as_vim_s_do() {
        let script = "printf 'on two  ab.cd  five\\nend'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        // With nothing selected there's nothing to take one into.
        let word = Object {
            around: false,
            of: Of::Word(Word::Small),
        };
        assert_eq!(joined.object(word, 1), None, "iw with nothing selected");
        assert_eq!(joined.picked(), None, "iw with nothing selected");
        // Each is what Neovim selects from the t of two.
        let from = (3, Span::Letters);
        let took = |object, times| taken(&joined, from, object, times);
        assert_eq!(took((false, Word::Small), 1), (5, "two".to_owned()));
        assert_eq!(took((true, Word::Small), 1), (7, "two  ".to_owned()));
        // Blanks between two words count as one of them.
        assert_eq!(took((false, Word::Small), 3), (9, "two  ab".to_owned()));
        // With no blanks after the last word, those before the first
        // are taken.
        assert_eq!(took((true, Word::Small), 2), (9, " two  ab".to_owned()));
        // A capital's word is everything between two blanks.
        let dotted = |object| taken(&joined, (10, Span::Letters), object, 1);
        assert_eq!(dotted((false, Word::Small)), (10, ".".to_owned()));
        assert_eq!(dotted((false, Word::Big)), (12, "ab.cd".to_owned()));
        assert_eq!(dotted((true, Word::Big)), (14, "ab.cd  ".to_owned()));
        // A selection by lines is by letters once it has taken one.
        let lines = taken(&joined, (3, Span::Lines), (false, Word::Small), 1);
        assert_eq!(lines, (5, "two".to_owned()), "V then iw");
    }

    #[test]
    fn a_bracket_or_a_quote_takes_what_it_holds_into_a_selection_as_vim_s_do() {
        let script = "printf 'say (a \"b c\" d) [\\n  e ]\\nend'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        // Each is what Neovim selects from the b, by letters and by
        // lines: the cursor's square after, and what's then copied.
        let took =
            |span, around, of, times| taken_of(&joined, (8, span), Object { around, of }, times);
        let (round, double) = (Of::Block('(', ')'), Of::Quote('"'));
        let by = Span::Letters;
        assert_eq!(took(by, false, double, 1), (true, 10, "b c".to_owned()));
        assert_eq!(took(by, true, double, 1), (true, 12, "\"b c\" ".to_owned()));
        assert_eq!(took(by, false, double, 2), (true, 11, "\"b c\"".to_owned()));
        assert_eq!(
            took(by, false, round, 1),
            (true, 13, "a \"b c\" d".to_owned())
        );
        assert_eq!(
            took(by, true, round, 1),
            (true, 14, "(a \"b c\" d)".to_owned())
        );
        // A selection by lines is by letters once it has taken one.
        let lines = took(Span::Lines, false, round, 1);
        assert_eq!(lines, (true, 13, "a \"b c\" d".to_owned()), "V then i(");
        // With none round the cursor, the next to open after it,
        // which here closes on the line below.
        let square = Of::Block('[', ']');
        assert_eq!(took(by, false, square, 1), (true, 3, "  e ".to_owned()));
        // And one the screen holds none of leaves the selection as it
        // stood, the kind it was.
        let angle = Of::Block('<', '>');
        assert_eq!(took(by, true, angle, 1), (false, 8, "b".to_owned()));
        let whole = "say (a \"b c\" d) [\n".to_owned();
        assert_eq!(took(Span::Lines, true, angle, 1), (false, 8, whole));
    }

    #[test]
    fn an_object_takes_a_line_s_end_and_goes_on_from_a_break_as_neovim_s_do() {
        let script = "printf 'f {\\n  a\\n  b\\n}\\nab cd\\nef\\nend'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        // What Neovim 0.12.6 answered to each run of keys and the
        // object after it, as `broke` says an answer.
        let took = |keys: &str, around, of| {
            typed(&joined, keys);
            let took = joined.object(Object { around, of }, 1);
            assert!(took.is_some(), "nothing was there to take after {keys}");
            broke(&joined)
        };
        let word = Of::Word(Word::Small);
        // With only its line's indent before the bracket that closes
        // it, a block's inside ends with the line before and takes
        // that line's end: the cursor goes to its break.
        let inside = took("9k_v", false, Of::Block('{', '}'));
        assert_eq!(inside, "v;2,0;3,3;__a$__b$;2,0", "v then a curly inside");
        // From a line's break a word is the next line's first.
        let on = took("9k4j_wv$", false, word);
        assert_eq!(on, "v;5,3;6,1;cd$ef;5,3", "v $ iw");
        // A selection begun on the break keeps the line's end, and
        // with both its ends there a word is the line's last letter.
        let back = took("9k4j_wv$o", false, word);
        assert_eq!(back, "v;5,5;5,2;_cd$;5,2", "v $ o iw");
        let alone = took("9k4j_wv$o$", false, word);
        assert_eq!(alone, "v;5,5;5,4;d$;5,4", "v $ o $ iw");
        // And a paragraph is taken by lines from one as from a letter.
        let lines = took("9k1j_v$", false, Of::Paragraph);
        let all = "f_{$__a$__b$}$ab_cd$ef$end$";
        assert_eq!(lines, format!("V;1,0;7,0;{all};1,0"), "v $ ip");
    }

    #[test]
    fn ip_and_ap_take_the_paragraph_under_the_cursor_by_lines_as_vim_s_do() {
        let script = "printf 'one\\ntwo\\n\\nthree\\n\\nend'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        let of = Of::Paragraph;
        let took = |span, around, times| {
            let took = taken_of(&joined, (1, span), Object { around, of }, times);
            (took, joined.picked())
        };
        // Each is what Neovim selects from the n of one, by lines
        // from then on, the cursor on its last line's first square.
        let by = Span::Letters;
        let two = (true, 0, "one\ntwo\n".to_owned());
        assert_eq!(took(by, false, 1), (two.clone(), Some(Picked::Lines(2))));
        // Around it, the line that holds nothing after it too.
        let three = (true, 0, "one\ntwo\n\n".to_owned());
        assert_eq!(took(by, true, 1), (three, Some(Picked::Lines(3))));
        // To `ip` such lines count as a paragraph does.
        let four = (true, 0, "one\ntwo\n\nthree\n".to_owned());
        assert_eq!(took(by, false, 3), (four, Some(Picked::Lines(4))));
        // Asked more than the screen holds, it stands as it was.
        let stood = (false, 1, "n".to_owned());
        assert_eq!(took(by, true, 9), (stood, Some(Picked::Characters(1))));
        // By lines from a paragraph's first line, it goes on to the
        // paragraph's end.
        assert_eq!(
            took(Span::Lines, false, 1),
            (two, Some(Picked::Lines(2))),
            "V then ip"
        );
    }

    #[test]
    fn a_selection_s_ends_on_wide_letters_are_the_letters_own_squares() {
        // Two letters two squares wide each, a blank, and a third.
        let script = "printf '\\346\\227\\245\\346\\234\\254 \\346\\227\\245\\nend'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        let word = (false, Word::Small);
        // Begun on the first, the word is taken on from it, and the
        // cursor rests on the second's own square.
        let both = taken(&joined, (0, Span::Letters), word, 1);
        assert_eq!(both, (2, "\u{65e5}\u{672c}".to_owned()));
        // `o` goes to a letter's own square too, not the one it
        // spills onto.
        joined.unselect();
        joined.go(Motion::LineStart, 1);
        joined.select(Span::Letters);
        joined.go(Motion::Right, 1);
        assert_eq!(stood(&joined).0.0, 2, "l over a wide letter");
        joined.other_end();
        joined.other_end();
        assert_eq!(stood(&joined).0.0, 2, "o and o again");
        assert_eq!(joined.picked(), Some(Picked::Characters(2)));
    }

    #[test]
    fn a_yank_that_scrolls_back_to_its_first_line_holds_all_it_copied_still() {
        let script = "i=1; while [ $i -le 60 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 30);
        joined.select(Span::Lines);
        joined.go(Motion::Down, 20);
        assert_eq!(
            (stood(&joined).1.as_str(), joined.back()),
            ("line 51", 4),
            "the selection's first line is still in view"
        );
        let (text, picked) = joined.yanked().expect("a selection to yank");
        assert_eq!(picked, Picked::Lines(21), "the yank's own count");
        assert!(
            text.starts_with("line 31\n") && text.ends_with("line 51\n"),
            "the yank copied {text:?}"
        );
        // The view comes back to the first line, in the middle as his
        // editor brings one that far off, and moving it leaves what
        // was copied selected whole for the window to light.
        assert_eq!(
            (stood(&joined).1.as_str(), joined.back()),
            ("line 31", 24),
            "the yank left the cursor or the view elsewhere"
        );
        assert_eq!(
            joined.picked(),
            Some(Picked::Lines(21)),
            "moving the view took the selection's end with it"
        );
    }

    #[test]
    fn the_window_s_own_cursor_goes_with_the_view_through_what_scrolled_off() {
        let script = "i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        let after = |what: &str, wanted: ((u16, u16), &str, usize)| {
            let ((at, says), back) = (stood(&joined), joined.back());
            assert_eq!((at, says.as_str(), back), wanted, "after {what}");
        };
        after("standing", ((3, 11), "end", 0));
        // A key that leaves the cursor on its line leaves it where it
        // is there: past the line's last letter, as the cell's own is.
        joined.scroll(Move::Put(Put::Bottom));
        after("z b", ((3, 11), "end", 0));
        // Up to within his margin of the top row, the view follows
        // the cursor back by the least that keeps the margin.
        joined.go(Motion::Up, 8);
        joined.go(Motion::LineEnd, 1);
        after("eight k", ((6, 4), "line 23", 1));
        // Half a screen back takes the cursor as far as the view
        // goes, in its column.
        joined.scroll(Move::Half { back: true });
        after("half back", ((6, 4), "line 17", 7));
        // By a line the view alone moves and the cursor keeps its
        // line, until that is within the margin of the last row.
        joined.scroll(Move::Lines(1));
        after("a line back", ((6, 5), "line 17", 8));
        joined.scroll(Move::Lines(3));
        after("three lines back", ((6, 7), "line 16", 11));
        // A screen back is two rows short of one, the cursor left the
        // margin over its last row: on a line too short for its
        // column, which the next line down gives it back.
        joined.scroll(Move::Screens(1));
        after("a screen back", ((5, 7), "line 8", 19));
        joined.go(Motion::Down, 2);
        after("two j", ((6, 7), "line 10", 17));
        // And a screen on leaves it the margin under the first row.
        joined.scroll(Move::Screens(-1));
        after("a screen on", ((6, 4), "line 17", 7));
        joined.scroll(Move::Half { back: false });
        after("half on", ((6, 4), "line 23", 1));
        // Past the newest screenful the view goes on as his editor's
        // does, two of its lines left over the last and rows of
        // nothing under it, and the cursor to the last line.
        joined.scroll(Move::Screens(-1));
        after("a screen on to the end", ((2, 2), "end", 0));
        // To an end the cursor keeps its column too, or the line's
        // last letter where it's shorter.
        joined.scroll(Move::Top);
        after("the top", ((5, 0), "line 1", 19));
        // Down from the oldest line to the newest brings the view home.
        joined.go(Motion::Down, 99);
        after("every j", ((2, 11), "end", 0));
        joined.scroll(Move::Top);
        joined.scroll(Move::Bottom);
        after("the bottom", ((2, 11), "end", 0));
    }

    #[test]
    fn a_count_before_half_a_screen_is_what_half_is_until_the_cell_has_other_rows() {
        let script = "i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (mut joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        // How far back each move in turn leaves the view.
        let backs = |joined: &Joined, moves: &[Move]| -> Vec<usize> {
            let after = |by: &Move| {
                joined.scroll(*by);
                joined.back()
            };
            moves.iter().map(after).collect()
        };
        let (on, back) = (Move::Half { back: false }, Move::Half { back: true });
        // Half of twelve rows is six, until a count says two, and
        // then three: whichever way the count went, both go by it.
        let moves = [back, Move::Along(2), back, on, Move::Along(-3), back, on];
        assert_eq!(backs(&joined, &moves), [6, 8, 10, 8, 5, 8, 5]);
        // At another width half a screen is still what he said, and
        // with other rows it's half of them again.
        joined.resize(Size {
            columns: TALL.columns + 2,
            ..TALL
        });
        let from = joined.back();
        assert_eq!(backs(&joined, &[back]), [from + 3], "at another width");
        joined.resize(Size { rows: 10, ..TALL });
        let from = joined.back();
        assert_eq!(backs(&joined, &[back]), [from + 5], "with other rows");
    }

    /// A cell that draws thirty lines and, told to, clears its screen
    /// and what scrolled off and draws again, as a session does when
    /// a line above what it shows has changed: first as many lines as
    /// `$1` says, and told again forty more.
    const REDRAWS: &str = "stty -echo; lines() { i=1; while [ $i -le $1 ]; do echo line $i; \
                           i=$((i+1)); done; }; redraws() { lines 30; printf end; read -r go; \
                           printf '\\033[2J\\033[H\\033[3J'; lines $1; printf again; \
                           read -r go; lines 40; printf grown; sleep 30; }; redraws";

    /// Tells the cell to go on, and waits until its newest reads
    /// `word` on some row, wherever the view is.
    pub(super) fn told_until(joined: &Joined, word: &str) {
        joined.write(b"\n".to_vec());
        awaits(joined, "the cell never drew again", |joined| {
            joined.lines(1).iter().any(|line| line.trim_end() == word)
        });
    }

    #[test]
    fn a_view_back_is_on_its_lines_again_once_a_cell_that_cleared_them_has_drawn_them() {
        let (joined, _, _) = shown(&format!("{REDRAWS} 30"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        // A screen of six rows keeps his cursor in its middle.
        let was = (stood(&joined), joined.back());
        assert_eq!(was, (((3, 2), "line 23".into()), 5));
        told_until(&joined, "again");
        joined.keep(Instant::now());
        assert_eq!((stood(&joined), joined.back()), was);
        // Back once more, the screen itself holds the view still
        // through every line the cell goes on to draw.
        joined.go(Motion::Up, 2);
        told_until(&joined, "grown");
        joined.go(Motion::Down, 1);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 22".into()), 6 + 40)
        );
    }

    /// A cell that draws as a far record's page does while it's still
    /// being read: thirty lines, a row of nothing and a foot of one
    /// row under them, its cursor left under the foot. Told to, it
    /// writes the foot again under three more lines, then under one
    /// more, and then takes the foot away for good and writes the
    /// page's two newest lines where it and the row of nothing
    /// stood, each time by going up to the row of nothing and
    /// erasing from there down, byte for byte as `portal-record`
    /// does at a width its foot's words fit in one row.
    const FOOTED: &str = "stty -echo; \
        rows() { i=$1; while [ $i -le $2 ]; do printf 'line %d\\033[0m\\033[0m\\n' $i; \
        i=$((i+1)); done; }; \
        foot() { printf '\\n\\033[38;2;183;182;157m still being read\\033[0m\\033[0m\\n'; }; \
        again() { printf '\\033[2F\\033[J'; }; \
        footed() { rows 1 30; foot; read -r go; again; rows 31 33; foot; read -r go; \
        again; rows 34 34; foot; read -r go; again; rows 35 36; sleep 30; }; footed";

    /// Joins that cell with the keys the window's, once its cursor
    /// is under its foot: the foot's words are on the screen before
    /// the end of their row is, and a key pressed between the two
    /// would go from a row over where the cell leaves its cursor.
    fn footed() -> Joined {
        let (joined, _, _) = shown(FOOTED, "still being read");
        awaits(&joined, "its cursor never came under its foot", |joined| {
            joined.stand(true);
            stood(joined).0 == (0, 5)
        });
        joined
    }

    /// Tells that cell to go on, waits until its newest line is
    /// `last` with its foot under it, or gone where it no longer
    /// `stands`, and looks as the window does at whatever a cell has
    /// drawn.
    fn footed_until(joined: &Joined, (last, stands): (&str, bool)) {
        joined.write(b"\n".to_vec());
        awaits(joined, "the cell never drew its foot again", |joined| {
            let lines = joined.lines(6);
            let said = |word: &str| lines.iter().any(|line| line.trim_end() == word);
            said(last) && said(" still being read") == stands
        });
        // The window asks for its cursor again after each thing it
        // hears, which moves one that no key has moved yet.
        joined.stand(true);
        joined.keep(Instant::now());
    }

    #[test]
    fn a_foot_a_page_writes_again_under_its_lines_leaves_a_cursor_held_over_it_on_its_line() {
        // Each step of the cell's: three lines more, one more, and
        // the foot gone for good with the page's last two in its place.
        let steps = [("line 33", true), ("line 34", true), ("line 36", false)];
        // Held on a line of the page's, he's on it through each: the
        // foot erased and written again reads as no screen cleared,
        // and the view goes back by as many lines as the page gained.
        let joined = footed();
        joined.go(Motion::Up, 3);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 2), "line 30".into()), 0),
            "three rows over the cell's cursor, before the page gains a line"
        );
        for (step, back) in steps.into_iter().zip([3, 4, 4]) {
            footed_until(&joined, step);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((0, 2), "line 30".into()), back),
                "held on a line of the page's, after {step:?}"
            );
        }
        // Held on the foot's own row, he keeps that row of the page,
        // the thirty-second, and reads there what the page writes on
        // it next: the foot is no line of the page's to stay on.
        let joined = footed();
        joined.go(Motion::Up, 1);
        assert_eq!(
            stood(&joined),
            ((0, 4), " still being read".into()),
            "one row over the cell's cursor, before the page gains a line"
        );
        for (step, back) in steps.into_iter().zip([1, 2, 2]) {
            footed_until(&joined, step);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((0, 2), "line 32".into()), back),
                "held on the foot's row, after {step:?}"
            );
        }
        // With no key pressed he rides the cell's own cursor, under
        // the foot, and under the page's last line once the foot has
        // gone: no row of nothing is left between him and the page.
        let joined = footed();
        for step in steps {
            footed_until(&joined, step);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((0, 5), String::new()), 0),
                "with no key pressed, after {step:?}"
            );
        }
        assert_eq!(
            joined.lines(6)[..5],
            ["line 32", "line 33", "line 34", "line 35", "line 36"]
                .map(|line| format!("{line:<40}")),
            "the page's newest lines once its foot has gone"
        );
    }

    /// A cell that draws as a session's screen does: thirty lines of
    /// talk over a block of two rows, its cursor left at the block's
    /// end, and for each count it's told that many more lines of
    /// talk written from the block's first row, the block again
    /// under them. No line it wrote before is touched but the
    /// block's own.
    const DRAWS_ON: &str = "stty -echo; n=0; \
        block() { printf '\\033[2K> box\\r\\n\\033[2Kstatus %d' $n; }; \
        add() { j=0; while [ $j -lt $1 ]; do n=$((n+1)); \
        printf '\\033[2Kline %d\\r\\n' $n; j=$((j+1)); done; }; \
        add 30; block; while read -r go; do printf '\\033[1A\\r'; add $go; block; done";

    /// Tells that cell to add so many lines of talk, waits until its
    /// block says how many there are by then, and looks as the
    /// window does at whatever a cell has drawn.
    fn talks_on(joined: &Joined, lines: u32, said: u32) {
        joined.write(format!("{lines}\n").into_bytes());
        let word = format!("status {said}");
        awaits(joined, "the cell never drew again", |joined| {
            joined.lines(1).iter().any(|line| line.trim_end() == word)
        });
        joined.keep(Instant::now());
    }

    #[test]
    fn lines_added_under_his_cursor_take_the_view_on_as_far_as_neovim_s_window_goes() {
        // What Neovim 0.12.6 answered over a `:terminal` of twelve
        // rows running that cell, with his `scrolloff`, its Normal
        // cursor so many lines over the last: the row the cursor is
        // on, from the first, and how many lines back the window
        // shows, once the cell has added a line, one more and three
        // more, and then after `k`. From the last line it follows;
        // from over it the text rides up with each line added until
        // the margin is under the cursor, and is held from then.
        let asked: [(u32, [(u16, usize); 4]); 6] = [
            (0, [(11, 0), (11, 0), (11, 0), (10, 0)]),
            (1, [(9, 0), (8, 0), (7, 2), (6, 2)]),
            (2, [(8, 0), (7, 0), (7, 3), (6, 3)]),
            (3, [(7, 0), (7, 1), (7, 4), (6, 4)]),
            (4, [(7, 1), (7, 2), (7, 5), (6, 5)]),
            (6, [(5, 1), (5, 2), (5, 5), (4, 5)]),
        ];
        for (over, answered) in asked {
            let (joined, _, _) = shown_in(DRAWS_ON, "status 30", TALL);
            joined.stand(true);
            // A key of his has moved the cursor, on the last line
            // too: until one has, it's the cell's own that's shown.
            joined.go(Motion::Up, over.max(1));
            if over == 0 {
                joined.go(Motion::Down, 1);
            }
            let reads = |joined: &Joined| {
                let ((_, row), text) = stood(joined);
                (row, joined.back(), text)
            };
            let mut found = Vec::new();
            for (lines, said) in [(1, 31), (1, 32), (3, 35)] {
                talks_on(&joined, lines, said);
                found.push(reads(&joined));
            }
            joined.go(Motion::Up, 1);
            found.push(reads(&joined));
            let places: Vec<(u16, usize)> =
                found.iter().map(|(row, back, _)| (*row, *back)).collect();
            assert_eq!(places, answered, "from {over} over the last line");
            // Two lines over the block or more he's on a line of the
            // talk, which is still his line after every one added.
            if over >= 2 {
                let line = 32 - over;
                let texts: Vec<&str> = found.iter().map(|(_, _, text)| text.as_str()).collect();
                let his = format!("line {line}");
                let over_it = format!("line {}", line - 1);
                assert_eq!(texts, [&his, &his, &his, &over_it], "from {over} over");
            }
        }
    }

    #[test]
    fn a_key_pressed_before_the_window_has_looked_goes_from_the_lines_he_was_on() {
        let (joined, _, _) = shown(&format!("{REDRAWS} 30"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        told_until(&joined, "again");
        joined.go(Motion::Up, 2);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 21".into()), 7)
        );
        // And so does a key that moves the view, the cursor kept in
        // the middle of it.
        let (joined, _, _) = shown(&format!("{REDRAWS} 30"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        told_until(&joined, "again");
        joined.scroll(Move::Lines(1));
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 22".into()), 6)
        );
        // And one that selects, one that searches on, one that yanks
        // what the cell's clearing has put out, and one that copies
        // the cursor's line.
        let firsts: [fn(&Joined); 4] = [
            |joined| joined.select(Span::Letters),
            |joined| drop(joined.seek(&Seek::Unlights)),
            |joined| drop(joined.yanked()),
            |joined| drop(joined.operated(Taken::Lines, 1)),
        ];
        for first in firsts {
            let (joined, _, _) = shown(&format!("{REDRAWS} 30"), "end");
            joined.stand(true);
            joined.go(Motion::Up, 8);
            told_until(&joined, "again");
            first(&joined);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((3, 2), "line 23".into()), 5)
            );
        }
    }

    #[test]
    fn a_window_made_wider_over_lines_the_screen_wrapped_leaves_him_on_his() {
        // Lines that took two rows each take one in a window twice as
        // wide, so half as many have scrolled off: no cell cleared
        // them, and the view isn't counted back to where it was. It's
        // put where his line is on the row of the window it was on:
        // the screen itself left the cursor four lines over it.
        let script = "i=1; while [ $i -le 30 ]; do \
                      echo line $i is as long as a row and half of another, to wrap; \
                      i=$((i+1)); done; printf end; sleep 30";
        let (mut joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 40);
        // What a row forty squares wide shows of a line.
        let row = |words: &str| {
            let line = format!("{words} is as long as a row and half of another");
            line[..40].trim_end().to_owned()
        };
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), row("line 11")), 37)
        );
        joined.resize(Size {
            columns: 80,
            ..SIZE
        });
        joined.keep(Instant::now());
        let whole = "line 11 is as long as a row and half of another, to wrap";
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), whole.into()), 17)
        );
    }

    #[test]
    fn a_cell_that_cleared_its_lines_and_drew_fewer_is_left_at_its_newest() {
        let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        told_until(&joined, "again");
        let cleared = Instant::now();
        joined.keep(cleared);
        // It has begun anew: as many lines much later aren't the ones
        // he was reading, though the window hasn't looked between.
        told_until(&joined, "grown");
        joined.keep(cleared + REDRAWN);
        assert_eq!(joined.back(), 0, "the view left the cell's newest");
    }

    #[test]
    fn a_talk_drawn_again_a_line_shorter_leaves_the_cursor_on_its_line() {
        // Under a view of the cell's newest, which no talk a line
        // shorter has as many lines above again: his line is there
        // all the same, a row further down.
        let (joined, _, _) = shown(&format!("{REDRAWS} 29"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 3), "line 29".into()), 0)
        );
        told_until(&joined, "again");
        // At the window's first look, and once the wait for more of
        // the talk has run out.
        let cleared = Instant::now();
        for after in [Duration::ZERO, REDRAWN] {
            joined.keep(cleared + after);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((3, 4), "line 29".into()), 0),
                "{after:?} after the cell drew again"
            );
        }
    }

    #[test]
    fn a_talk_drawn_again_too_short_for_his_line_puts_the_cursor_on_no_row_under_it() {
        // A talk one line longer than the screen, so that his line
        // counted from its top is still a row of the screen: one the
        // cell draws nothing on, its talk begun anew.
        let tall = Size { rows: 30, ..SIZE };
        let (joined, _, _) = shown_in(&format!("{REDRAWS} 2"), "end", tall);
        joined.stand(true);
        joined.go(Motion::Up, 25);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 4), "line 6".into()), 0)
        );
        told_until(&joined, "again");
        let cleared = Instant::now();
        for after in [Duration::ZERO, REDRAWN] {
            joined.keep(cleared + after);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((3, 0), "line 1".into()), 0),
                "{after:?} after the cell drew again"
            );
        }
    }

    #[test]
    fn a_key_pressed_on_a_talk_drawn_again_a_line_shorter_isn_t_taken_back() {
        let (joined, _, _) = shown(&format!("{REDRAWS} 29"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        told_until(&joined, "again");
        // It goes from his line, and the window's later looks leave
        // him where it took him.
        joined.go(Motion::Up, 1);
        let cleared = Instant::now();
        for after in [REDRAWN / 2, REDRAWN] {
            joined.keep(cleared + after);
            assert_eq!(
                (stood(&joined), joined.back()),
                (((3, 3), "line 28".into()), 0),
                "{after:?} after the cell drew again"
            );
        }
    }

    /// A cell that draws thirty lines and, told to, clears its screen
    /// and what scrolled off and draws them again as a talk does that
    /// has changed above what he reads: under `$1` lines more, from
    /// its line `$2` on, and the lines from thirty-one to `$3` after.
    const CHANGES_ABOVE: &str = "stty -echo; lines() { i=$1; while [ $i -le $2 ]; do echo line $i; \
                                 i=$((i+1)); done; }; changes() { lines 1 30; printf end; \
                                 read -r go; printf '\\033[2J\\033[H\\033[3J'; i=0; \
                                 while [ $i -lt $1 ]; do echo more $i; i=$((i+1)); done; \
                                 lines $2 $3; printf again; sleep 30; }; changes";

    /// Stands `up` rows back over the talk `script` draws, where the
    /// cursor reads `was`, and holds that it reads so still once the
    /// talk is drawn again: at once, and when the window's own look
    /// at the drawing is over. What fails says which talk as `said`.
    fn stays_through(script: &str, up: u32, was: &(((u16, u16), String), usize), said: &str) {
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, up);
        let on = (stood(&joined), joined.back());
        assert_eq!(&on, was, "{said}, before it is drawn again");
        told_until(&joined, "again");
        let cleared = Instant::now();
        for after in [Duration::ZERO, REDRAWN] {
            joined.keep(cleared + after);
            let on = (stood(&joined), joined.back());
            assert_eq!(&on, was, "{said}, {after:?} after");
        }
    }

    #[test]
    fn a_talk_drawn_again_with_other_lines_above_him_leaves_the_cursor_on_what_he_read() {
        // A count from the talk's top finds the lines he was on only
        // while as many are above them as were: two more, or two
        // fewer, and it's what his rows read that finds them. From a
        // view that's back, and from one of the cell's newest.
        let stands = [(8, ((3, 2), "line 23"), 5), (2, ((3, 3), "line 29"), 0)];
        for (more, from) in [(2, 1), (0, 3)] {
            for (up, (at, reads), back) in stands {
                let script = format!("{CHANGES_ABOVE} {more} {from} 30");
                let was = ((at, reads.to_owned()), back);
                let said = format!("{more} more and from line {from}, {up} up");
                stays_through(&script, up, &was, &said);
            }
        }
    }

    #[test]
    fn a_talk_drawn_again_under_far_more_lines_leaves_the_cursor_on_what_he_read() {
        // A session's record is its newest talk at once and is drawn
        // again whole under all the talk before it: forty lines more
        // above him are within what the count from the top is looked
        // round, three thousand aren't, and thirty thousand are more
        // than the screen keeps. His rows are as far from the talk's
        // end as they were. From a view that's back, and from one of
        // the cell's newest.
        let stands = [(8, ((3, 2), "line 23"), 5), (2, ((3, 3), "line 29"), 0)];
        for more in [40, 3000, 30000] {
            for (up, (at, reads), back) in stands {
                let script = format!("{CHANGES_ABOVE} {more} 1 30");
                let was = ((at, reads.to_owned()), back);
                stays_through(&script, up, &was, &format!("{more} more, {up} up"));
            }
        }
    }

    #[test]
    fn a_talk_drawn_again_longer_over_him_and_under_leaves_the_cursor_on_what_he_read() {
        // Three thousand lines more above him and ten more under, in
        // the one drawing: his rows are ten further from the talk's
        // end, which is near enough the line he was on to be found.
        let stands = [(8, ((3, 2), "line 23"), 15), (2, ((3, 3), "line 29"), 10)];
        for (up, (at, reads), back) in stands {
            let (joined, _, _) = shown(&format!("{CHANGES_ABOVE} 3000 1 40"), "end");
            joined.stand(true);
            joined.go(Motion::Up, up);
            told_until(&joined, "again");
            joined.keep(Instant::now());
            let on = ((at, reads.to_owned()), back);
            assert_eq!((stood(&joined), joined.back()), on, "{up} up");
        }
    }

    #[test]
    fn a_talk_drawn_again_that_says_his_lines_once_more_under_them_leaves_him_on_his_own() {
        // The same thirty lines said again under the first: the
        // second saying of his is as far from the talk's end as his
        // were, and the count from its top is on his own, which is
        // looked round first.
        let script = "stty -echo; lines() { i=1; while [ $i -le 30 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; lines; lines; printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let was = (stood(&joined), joined.back());
        assert_eq!(was, (((3, 2), "line 23".into()), 5), "where he stood");
        told_until(&joined, "again");
        joined.keep(Instant::now());
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 23".into()), 35),
            "he was put on the lines said again"
        );
    }

    #[test]
    fn a_talk_looked_at_half_drawn_again_leaves_the_cursor_on_what_he_read_once_it_is_whole() {
        // The window looks while only the talk before his is drawn:
        // no rows read as his by either count, since the talk's end
        // isn't there yet. They're looked for from its end again at
        // the next look, when it is.
        let script = "stty -echo; lines() { i=1; while [ $i -le 30 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; i=0; while [ $i -lt 3000 ]; do \
                      echo more $i; i=$((i+1)); done; printf half; read -r go; \
                      printf '\\r'; lines; printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let was = (stood(&joined), joined.back());
        assert_eq!(was, (((3, 2), "line 23".into()), 5), "where he stood");
        told_until(&joined, "half");
        joined.keep(Instant::now());
        let (on, _) = stood(&joined);
        assert_eq!(on, (3, 2), "his square, on rows that aren't his yet");
        told_until(&joined, "again");
        joined.keep(Instant::now());
        let on = (stood(&joined), joined.back());
        assert_eq!(on, was, "found from the talk's end once it's there");
    }

    /// A cell that draws thirty lines and, told to, clears its screen
    /// and what scrolled off and draws them again from its line `$1`
    /// on, and told again does the same from its line `$2` on.
    const CLEARS_TWICE: &str = "stty -echo; lines() { i=$1; while [ $i -le 30 ]; do echo line $i; \
                                i=$((i+1)); done; }; clears() { lines 1; printf end; \
                                read -r go; printf '\\033[2J\\033[H\\033[3J'; lines $1; \
                                printf again; read -r go; printf '\\033[2J\\033[H\\033[3J'; \
                                lines $2; printf anew; sleep 30; }; clears";

    #[test]
    fn a_talk_drawn_shorter_and_then_again_leaves_the_cursor_on_what_he_read() {
        // A talk drawn two lines shorter under a view of its newest
        // never has as many lines above again, so its lines are owed
        // until the wait runs out. Drawn once more before the window
        // next looks, as short, a line longer or as long as it first
        // was, it's still his lines he's put on: within the wait and
        // long after it, with no key of his between.
        for anew in [3, 2, 1] {
            for late in [REDRAWN / 2, REDRAWN * 4] {
                let (joined, _, _) = shown(&format!("{CLEARS_TWICE} 3 {anew}"), "end");
                joined.stand(true);
                joined.go(Motion::Up, 2);
                let was = (((3, 3), "line 29".to_owned()), 0);
                assert_eq!((stood(&joined), joined.back()), was);
                told_until(&joined, "again");
                let cleared = Instant::now();
                joined.keep(cleared);
                assert_eq!((stood(&joined), joined.back()), was, "drawn shorter");
                told_until(&joined, "anew");
                joined.keep(cleared + late);
                assert_eq!(
                    (stood(&joined), joined.back()),
                    was,
                    "drawn again from line {anew}, {late:?} after the first"
                );
            }
        }
    }

    #[test]
    fn a_talk_drawn_again_much_shorter_leaves_the_cursor_on_what_he_read() {
        // Two rows stand under his cursor, and the talk is drawn
        // again eight lines shorter above him, then nineteen: counted
        // from its top his line is past its end, and it's what his
        // rows read that finds them, as far from its end as they
        // were.
        for from in [9, 20] {
            let script = format!("{CHANGES_ABOVE} 0 {from} 30");
            let was = (((3, 3), "line 29".to_owned()), 0);
            stays_through(&script, 2, &was, &format!("from line {from}"));
        }
    }

    #[test]
    fn a_talk_drawn_again_longer_with_no_key_since_the_last_leaves_the_cursor_on_what_he_read() {
        // A talk drawn again as it was is counted back to his lines
        // by the window's own look, and no key says after it that
        // he's kept there. Drawn once more with two lines more above
        // him, it reads as lines added: it's the cursor taken off
        // its line that says the cell cleared them.
        let (joined, _, _) = shown(&format!("{CLEARS_TWICE} 1 -1"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = (((3, 3), "line 29".to_owned()), 0);
        assert_eq!((stood(&joined), joined.back()), was);
        told_until(&joined, "again");
        let cleared = Instant::now();
        joined.keep(cleared);
        assert_eq!((stood(&joined), joined.back()), was, "drawn as it was");
        told_until(&joined, "anew");
        joined.keep(cleared + REDRAWN * 4);
        assert_eq!((stood(&joined), joined.back()), was, "drawn longer");
    }

    #[test]
    fn a_key_long_after_a_cell_cleared_its_lines_goes_from_its_newest() {
        let (joined, _, _) = shown(&format!("{REDRAWS} 2"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        told_until(&joined, "again");
        let long_since = Instant::now()
            .checked_sub(REDRAWN)
            .expect("the clock is older than the wait");
        joined.keep(long_since);
        told_until(&joined, "grown");
        // From the first row of the newest six, where the cell's
        // clearing left the cursor: a row back keeps his margin over
        // the line under it.
        joined.go(Motion::Down, 1);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 37".into()), 1),
            "the key went from somewhere else than the cell's newest"
        );
    }

    #[test]
    fn a_join_keeps_as_many_lines_as_it_was_started_with_and_a_cell_s_as_many_as_ever() {
        // More lines than a cell's screen keeps, each of one row.
        let script = "i=1; while [ $i -le 10100 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let kept = |joined: &Joined| joined.screen.lock().history_size();
        let (cell, _, _) = shown(script, "end");
        assert_eq!(kept(&cell), HISTORY, "what a cell's screen keeps");
        // A join that says its own keeps every line of these, all
        // but the screen's own rows of them scrolled off its top.
        let words = ["sh".to_owned(), "-c".to_owned(), script.to_owned()];
        let long = Joined::start_keeping(&words, SIZE, 2 * HISTORY, |_| {});
        let long = long.expect("a shell joins");
        let all = 10_101 - usize::from(SIZE.rows);
        awaits(&long, "it never drew its lines", |long| kept(long) >= all);
        assert_eq!(kept(&long), all, "what a longer screen keeps");
        assert_eq!((cell.keeps, long.keeps), (HISTORY, 2 * HISTORY));
    }

    #[test]
    fn a_view_back_past_what_the_screen_keeps_is_on_its_lines_once_they_re_drawn_again() {
        // The first line kept isn't the first of the cell's talk once
        // more has scrolled off than the screen keeps, so a count
        // from it would put him on other lines: it's what his rows
        // read that finds them.
        let script = "stty -echo; lines() { i=1; while [ $i -le 10010 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; lines; printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let was = (stood(&joined), joined.back());
        assert_eq!(was, (((3, 2), "line 10003".into()), 5));
        told_until(&joined, "again");
        joined.keep(Instant::now());
        assert_eq!((stood(&joined), joined.back()), was);
    }

    #[test]
    fn a_view_back_past_what_the_screen_keeps_is_on_its_lines_after_a_talk_seen_half_drawn() {
        // The first look finds the talk part drawn and his rows not
        // on it, and leaves the view on its newest: it's where he
        // stood as the cell cleared that they're looked for from
        // once they're drawn, not where that look left him, which
        // is further from them than rows are looked for.
        let (joined, _, _) = shown(FILLS_IN_TWO, "end");
        joined.stand(true);
        joined.go(Motion::Up, 150);
        let was = (stood(&joined), joined.back());
        assert_eq!(was, (((3, 2), "line 10151".into()), 147));
        told_until(&joined, "part");
        let cleared = Instant::now();
        joined.keep(cleared);
        assert_eq!(joined.back(), 0, "the view was held on a talk half drawn");
        told_until(&joined, "again");
        joined.keep(cleared);
        assert_eq!((stood(&joined), joined.back()), was);
    }

    #[test]
    fn past_what_the_screen_keeps_a_talk_drawn_again_longer_under_him_leaves_him_on_his_line() {
        // Two lines more under his than there were: the row he was
        // on reads another line, and his is shown on it again.
        let script = "stty -echo; lines() { i=1; while [ $i -le 10010 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; lines; echo one; echo two; \
                      printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!(was, ((3, 3), "line 10009".into()));
        told_until(&joined, "again");
        joined.keep(Instant::now());
        assert_eq!((stood(&joined), joined.back()), (was, 2));
    }

    #[test]
    fn a_view_back_is_where_it_was_once_a_cell_gives_up_the_screen_it_took() {
        // The screen a full-screen program takes holds nothing that
        // scrolled off, which reads as the cell having cleared it.
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; printf '\\033[?1049h\\033[Hother'; read -r go; \
                      printf '\\033[?1049l'; read -r go; printf '\\033[?1049h\\033[Hother'; \
                      read -r go; printf '\\033[?1049l'; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let was = (stood(&joined), joined.back());
        // Given up at once, and given up long after it was taken: the
        // view is where it was both times, and the cursor the second
        // time is the one the other screen was left with.
        let after = [
            (Duration::ZERO, was),
            (REDRAWN, (((3, 5), "line 26".into()), 5)),
        ];
        for (long, wanted) in after {
            joined.write(b"\n".to_vec());
            awaits(&joined, "the cell's other screen", |joined| {
                row(joined, 0) == "other"
            });
            let taken = Instant::now();
            joined.keep(taken);
            joined.keep(taken + long);
            joined.write(b"\n".to_vec());
            awaits(&joined, "the cell's own screen", |joined| {
                !joined.mode().contains(TermMode::ALT_SCREEN)
            });
            joined.keep(taken + long);
            assert_eq!((stood(&joined), joined.back()), wanted);
        }
    }

    #[test]
    fn a_view_back_is_on_its_lines_again_though_the_cell_drew_them_in_two_goes() {
        // The first go draws a row fewer than the view he was
        // reading ended on.
        let (joined, _, _) = shown(&format!("{REDRAWS} 24"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        told_until(&joined, "again");
        let cleared = Instant::now();
        joined.keep(cleared);
        // His own line is drawn, and has the cursor meanwhile.
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 3), "line 23".into()), 0),
            "lines that aren't drawn yet were shown"
        );
        told_until(&joined, "grown");
        joined.keep(cleared + REDRAWN / 2);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 23".into()), 39)
        );
    }

    #[test]
    fn a_key_pressed_while_a_cell_draws_its_lines_again_doesn_t_lose_him_his_place() {
        // Whatever key lands between the cell's two goes: one that
        // moves the cursor, one that takes the view back over the
        // little that's drawn, or one that selects.
        let firsts: [fn(&Joined); 3] = [
            |joined| joined.go(Motion::Right, 1),
            |joined| joined.scroll(Move::Half { back: true }),
            |joined| joined.select(Span::Letters),
        ];
        // The column each leaves the cursor in.
        for (first, column) in firsts.into_iter().zip([4, 3, 3]) {
            let (joined, _, _) = shown(&format!("{REDRAWS} 24"), "end");
            joined.stand(true);
            joined.go(Motion::Up, 8);
            told_until(&joined, "again");
            first(&joined);
            told_until(&joined, "grown");
            joined.keep(Instant::now());
            assert_eq!(
                (stood(&joined), joined.back()),
                (((column, 2), "line 23".into()), 39)
            );
        }
    }

    /// A cell that draws thirty lines and goes on each time it's told
    /// to: with five lines more, then three, then two.
    const TALKS: &str = "stty -echo; lines() { i=$1; while [ $i -le $2 ]; do echo line $i; \
                         i=$((i+1)); done; }; lines 1 30; printf end; read -r go; echo; \
                         lines 31 34; printf more; read -r go; echo; lines 35 36; \
                         printf most; read -r go; echo; echo line 37; printf last; sleep 30";

    #[test]
    fn lines_he_reads_on_the_cell_s_newest_stay_shown_while_the_cell_goes_on() {
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!((&was, joined.back()), (&((3, 3), "line 29".into()), 0));
        // The view goes on the one line that puts the margin of a
        // window this short under his cursor, as his editor's does,
        // and is held from there.
        let held = ((3, 2), "line 29".to_owned());
        told_until(&joined, "more");
        assert_eq!((stood(&joined), joined.back()), (held.clone(), 4));
        told_until(&joined, "most");
        assert_eq!((stood(&joined), joined.back()), (held, 7));
        // The cell's newest is followed from its last line, as his
        // editor's Normal follows a terminal from its last.
        joined.scroll(Move::Bottom);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 5), "most".into()), 0)
        );
        told_until(&joined, "last");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 5), "last".into()), 0)
        );
    }

    #[test]
    fn the_cell_s_newest_is_followed_from_its_last_line_and_held_from_any_other() {
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        assert_eq!((stood(&joined), joined.back()), (((2, 5), "end".into()), 0));
        told_until(&joined, "more");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 5), "more".into()), 0)
        );
        // Held from the line over it, once the view has gone on the
        // two lines that put the margin under his cursor.
        joined.go(Motion::Up, 1);
        told_until(&joined, "most");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 2), "line 34".into()), 1)
        );
    }

    #[test]
    fn a_row_pointed_at_is_the_line_he_was_shown_on_it_whatever_the_cell_drew_since() {
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        assert_eq!(stood(&joined), ((3, 3), "line 29".into()));
        // The cell draws five lines more before the window draws a
        // frame: the row over his cursor's shows him line 28 still.
        told_until(&joined, "more");
        joined.point(1, 2);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((1, 2), "line 28".into()), 5)
        );
    }

    /// What each row of a cell's screen reads now, whatever its
    /// size.
    fn every_row(joined: &Joined) -> Vec<String> {
        let size = joined.size();
        let mut frame = Frame::new(size.columns, size.rows);
        joined.draw(&mut frame);
        (0..size.rows).map(|row| frame.row_text(row)).collect()
    }

    /// The cell's lines of those numbers, then the words after them,
    /// then rows of nothing to the foot of a screen of twelve.
    fn twelve(lines: std::ops::RangeInclusive<u32>, then: &[&str]) -> Vec<String> {
        let mut rows: Vec<String> = lines.map(|line| format!("line {line}")).collect();
        rows.extend(then.iter().map(|word| (*word).to_owned()));
        rows.resize(usize::from(TALL.rows), String::new());
        rows
    }

    #[test]
    fn rows_of_nothing_under_the_last_line_fill_as_the_cell_goes_on_under_lines_he_reads() {
        // `zt` two lines over the last leaves his margin over the
        // line and five rows of nothing under the cell's last.
        let (joined, _, _) = shown_in(TALKS, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.scroll(Move::Put(Put::Top));
        let on = ((3, 4), "line 29".to_owned());
        let shown = |joined: &Joined| (every_row(joined), stood(joined), joined.back());
        let past = (twelve(25..=30, &["end"]), on.clone(), 0);
        assert_eq!(shown(&joined), past, "after z t");
        // The cell's next five lines fill them, the window on its
        // first line still, and the three after those leave it that
        // many back.
        told_until(&joined, "more");
        let words = ["end", "line 31", "line 32", "line 33", "line 34", "more"];
        let filled = twelve(25..=30, &words);
        assert_eq!(shown(&joined), (filled.clone(), on.clone(), 0), "filled");
        told_until(&joined, "most");
        assert_eq!(shown(&joined), (filled.clone(), on, 3), "held");
        joined.go(Motion::Down, 1);
        let under = ((3, 5), "line 30".to_owned());
        assert_eq!(shown(&joined), (filled, under, 3), "after j");
    }

    #[test]
    fn rows_of_nothing_fill_before_a_cell_followed_from_its_last_line_takes_the_view_on() {
        // `zz` on the last line leaves it in the middle, six rows of
        // nothing under it.
        let (joined, _, _) = shown_in(TALKS, "end", TALL);
        joined.stand(true);
        joined.scroll(Move::Put(Put::Middle));
        let shown = |joined: &Joined| (every_row(joined), stood(joined), joined.back());
        let on = |row: u16, word: &str| ((3, row), word.to_owned());
        let past = (twelve(26..=30, &["end"]), on(5, "end"), 0);
        assert_eq!(shown(&joined), past, "after z z");
        // Five lines more fill five of them, the cursor gone on to
        // the cell's last line, and three more take the view on.
        told_until(&joined, "more");
        let words = ["end", "line 31", "line 32", "line 33", "line 34", "more"];
        let filled = (twelve(26..=30, &words), on(10, "more"), 0);
        assert_eq!(shown(&joined), filled, "five lines on");
        told_until(&joined, "most");
        let words = [
            "end", "line 31", "line 32", "line 33", "line 34", "more", "line 35", "line 36", "most",
        ];
        let followed = (twelve(28..=30, &words), on(11, "most"), 0);
        assert_eq!(shown(&joined), followed, "three lines more");
    }

    #[test]
    fn a_window_past_the_end_stays_at_the_last_line_s_key_and_is_filled_by_the_first_s() {
        let (joined, _, _) = shown_in(TALKS, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.scroll(Move::Put(Put::Top));
        // G goes to a last line that's shown already, and his
        // editor's window stays where it is for that.
        joined.scroll(Move::Bottom);
        let past = twelve(25..=30, &["end"]);
        assert_eq!(
            (every_row(&joined), stood(&joined)),
            (past, ((2, 6), "end".into())),
            "after G"
        );
        joined.scroll(Move::Top);
        assert_eq!(
            (every_row(&joined), joined.back()),
            (twelve(1..=12, &[]), 19),
            "after g g"
        );
        // The cell's own keys are typed at its newest, the window
        // filled again.
        joined.scroll(Move::Bottom);
        joined.scroll(Move::Put(Put::Top));
        assert_eq!(
            every_row(&joined),
            twelve(27..=30, &["end"]),
            "z t on the last"
        );
        joined.stand(false);
        assert_eq!(
            every_row(&joined),
            twelve(20..=30, &["end"]),
            "the cell's keys"
        );
        joined.stand(true);
        assert_eq!(
            every_row(&joined),
            twelve(20..=30, &["end"]),
            "the window's again"
        );
    }

    #[test]
    fn a_closed_fold_is_one_row_of_a_window_a_line_on_takes_past_the_end() {
        let script = format!("printf 'a\\nb\\n{BOXED}'; sleep 30");
        let joined = every_fold_closed(&script, "$ last");
        assert_eq!(read(&joined), ["a", "b", "one", CLOSED, "two", LAST]);
        // Two lines on, two rows of nothing are under the last fold,
        // the cursor on it still.
        joined.scroll(Move::Lines(-2));
        assert_eq!(read(&joined), ["one", CLOSED, "two", LAST, "", ""]);
        assert_eq!((stood(&joined), joined.back()), (((0, 3), LAST.into()), 0));
        joined.scroll(Move::Lines(1));
        assert_eq!(read(&joined), ["b", "one", CLOSED, "two", LAST, ""]);
        // A screen of six rows keeps his cursor in its middle, which
        // a line up brings it to: the window is filled.
        joined.go(Motion::Up, 1);
        assert_eq!(read(&joined), ["a", "b", "one", CLOSED, "two", LAST]);
        assert_eq!(stood(&joined), ((2, 4), "two".into()));
    }

    /// A cell of thirty lines and an end that clears them all when
    /// told to go on, says it's new, and at the next draws them all
    /// again.
    const CLEARS: &str = "stty -echo; lines() { i=1; while [ $i -le 30 ]; do echo line $i; \
                          i=$((i+1)); done; }; clear() { printf '\\033[2J\\033[H\\033[3J'; }; \
                          lines; printf end; read -r go; clear; printf new; read -r go; \
                          clear; lines; printf again; sleep 30";

    #[test]
    fn a_cell_that_cleared_its_lines_is_shown_whole_until_it_has_drawn_them_again() {
        let (joined, _, _) = shown_in(CLEARS, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.scroll(Move::Put(Put::Top));
        let on = ((3, 4), "line 29".to_owned());
        let past = (twelve(25..=30, &["end"]), on.clone());
        assert_eq!((every_row(&joined), stood(&joined)), past, "after z t");
        // None of the lines he left rows of nothing under are there
        // now, and what the cell drew in their place is on its first
        // row. The wait for its lines is counted from one moment
        // here, so no pause of the machine's runs it out.
        told_until(&joined, "new");
        let cleared = Instant::now();
        joined.keep(cleared);
        assert_eq!(
            row(&joined, 0),
            "new",
            "the first row of a cell that cleared"
        );
        // Drawn again, they're under the window he left past them.
        told_until(&joined, "again");
        joined.keep(cleared);
        let again = (twelve(25..=30, &["again"]), on);
        assert_eq!((every_row(&joined), stood(&joined)), again, "drawn again");
    }

    /// A cell that cleared with him two lines up from its end, on
    /// line 29, and has drawn `new` so far: the cell and when its
    /// screen was last kept.
    fn cleared_under_him() -> (Joined, Instant) {
        let (joined, _, _) = shown(CLEARS, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let on = ((3, 3), "line 29".to_owned());
        assert_eq!(stood(&joined), on, "two lines up");
        told_until(&joined, "new");
        let cleared = Instant::now();
        joined.keep(cleared);
        (joined, cleared)
    }

    #[test]
    fn a_click_on_what_a_cell_that_cleared_has_drawn_so_far_leaves_his_lines_owed_him() {
        let (joined, cleared) = cleared_under_him();
        // The square pressed is one of what the cell has drawn so
        // far, as a key goes over that, and he's put back on his
        // line all the same once it's there, at the column pressed.
        joined.point(1, 0);
        assert_eq!(stood(&joined), ((1, 0), "new".to_owned()), "the click");
        told_until(&joined, "again");
        joined.keep(cleared);
        let back = ((1, 3), "line 29".to_owned());
        assert_eq!(stood(&joined), back, "drawn again");
    }

    #[test]
    fn y_y_on_what_a_cell_that_cleared_has_drawn_so_far_leaves_his_lines_owed_him() {
        let (joined, cleared) = cleared_under_him();
        // The line copied is one of what the cell has drawn so far,
        // as a key goes over that, and he's put back on his line all
        // the same once it's there, at the column the keys left.
        joined.go(Motion::Up, 9);
        let new = Some(("new\n".to_owned(), Picked::Lines(1)));
        assert_eq!(joined.operated(Taken::Lines, 1), new);
        told_until(&joined, "again");
        joined.keep(cleared);
        let back = ((2, 3), "line 29".to_owned());
        assert_eq!(stood(&joined), back, "drawn again");
    }

    #[test]
    fn capital_g_under_rows_the_cell_filled_leaves_the_window_on_its_first_line() {
        let (joined, _, _) = shown_in(TALKS, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.scroll(Move::Put(Put::Top));
        told_until(&joined, "more");
        // The five lines the cell added filled the window, so its
        // last line is shown: G goes to it and the window stays.
        joined.scroll(Move::Bottom);
        let shown = |joined: &Joined| (every_row(joined), stood(joined), joined.back());
        let on = |word: &str| ((3, 11), word.to_owned());
        let words = ["end", "line 31", "line 32", "line 33", "line 34", "more"];
        let filled = (twelve(25..=30, &words), on("more"), 0);
        assert_eq!(shown(&joined), filled, "after G");
        // From there the cell is followed.
        told_until(&joined, "most");
        let words = [
            "end", "line 31", "line 32", "line 33", "line 34", "more", "line 35", "line 36", "most",
        ];
        let followed = (twelve(28..=30, &words), on("most"), 0);
        assert_eq!(shown(&joined), followed, "three lines on");
    }

    /// A cell that draws more lines than the screen keeps, goes on
    /// with three more when told to, and told again clears them all
    /// and says it's new.
    const FULL: &str = "stty -echo; i=1; while [ $i -le 10010 ]; do echo line $i; i=$((i+1)); \
                        done; printf end; read -r go; echo; echo one; echo two; printf more; \
                        read -r go; printf '\\033[2J\\033[H\\033[3Jnew'; sleep 30";

    #[test]
    fn past_what_the_screen_keeps_rows_of_nothing_fill_and_go_with_the_lines_cleared() {
        // `zz` on the last line leaves six rows of nothing under it,
        // and the cell is followed from it: the screen keeps no more
        // lines to count what it adds by, and the three it adds fill
        // three of them all the same.
        let (joined, _, _) = shown_in(FULL, "end", TALL);
        joined.stand(true);
        joined.scroll(Move::Put(Put::Middle));
        let past = twelve(10006..=10010, &["end"]);
        assert_eq!(every_row(&joined), past, "after z z");
        told_until(&joined, "more");
        let words = ["end", "one", "two", "more"];
        assert_eq!(
            (every_row(&joined), stood(&joined)),
            (twelve(10006..=10010, &words), ((3, 8), "more".to_owned())),
            "three lines on"
        );
        // Two lines up and put first, five rows of nothing are
        // under lines he reads, and none under what the cell draws
        // once it has cleared them.
        joined.go(Motion::Up, 2);
        joined.scroll(Move::Put(Put::Top));
        let held = twelve(10008..=10010, &words);
        assert_eq!(every_row(&joined), held, "after k, k, z t");
        told_until(&joined, "new");
        assert_eq!(row(&joined, 0), "new", "the first row once cleared");
    }

    #[test]
    fn rows_of_nothing_go_at_another_size_and_on_the_cell_s_other_screen() {
        let (mut joined, _, _) = shown_in(TALKS, "end", TALL);
        joined.stand(true);
        joined.scroll(Move::Put(Put::Top));
        let past = twelve(27..=30, &["end"]);
        assert_eq!(every_row(&joined), past, "z t on the last");
        joined.resize(Size { rows: 10, ..TALL });
        let mut ten: Vec<String> = (22..=30).map(|line| format!("line {line}")).collect();
        ten.push("end".to_owned());
        assert_eq!(every_row(&joined), ten, "at another size");
        // The screen a program takes in place of the cell's own has
        // no last line he left: it's shown from its first row, and
        // so in place of one that nothing had scrolled off. On that
        // one a screen on puts the last line the cell wrote first,
        // and no key the screen's own rows under it, which would
        // show him nothing.
        let script = "stty -echo; printf 'a\\nb\\nend'; read -r go; \
                      printf '\\033[?1049h\\033[Hother\\nb\\nc'; read -r go; \
                      printf '\\033[?1049l'; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.scroll(Move::Screens(-1));
        // His margin is kept from the window's first row, on the
        // screen's own rows under the cell's last line.
        let under = ((0, 4), String::new());
        let shown = |joined: &Joined| (row(joined, 0), stood(joined));
        let ended = ("end".to_owned(), under);
        assert_eq!(shown(&joined), ended, "a screen on");
        joined.scroll(Move::Lines(-3));
        assert_eq!(shown(&joined), ended, "three lines on");
        joined.scroll(Move::Bottom);
        joined.scroll(Move::Put(Put::Top));
        assert_eq!(row(&joined, 0), "end", "the first row, after G and z t");
        joined.write(b"\n".to_vec());
        awaits(
            &joined,
            "the first row of the cell's other screen",
            |joined| row(joined, 0) == "other",
        );
        // Nor does the cell's own, given back, have one he left on
        // the other.
        joined.scroll(Move::Lines(-2));
        joined.write(b"\n".to_vec());
        awaits(
            &joined,
            "the first row of the cell's own screen",
            |joined| row(joined, 0) == "a",
        );
    }

    #[test]
    fn a_search_from_a_window_past_the_end_brings_it_as_a_key_does_and_typed_fills_it() {
        // In a window of thirty rows a word five lines up is a line
        // over one that shows from line 27, and near it: the window
        // goes up to leave his margin over it, as it does at a key,
        // with twenty of its twenty-five rows of nothing left.
        let (joined, _, _) = shown_in(TALKS, "end", Size { rows: 30, ..TALL });
        joined.stand(true);
        joined.scroll(Move::Put(Put::Top));
        let kept = Seek::Keeps {
            said: "line 26".to_owned(),
            back: true,
        };
        assert_eq!(joined.seek(&kept), Some(Found::At(None)), "a word over it");
        let mut near: Vec<String> = (22..=30).map(|line| format!("line {line}")).collect();
        near.push("end".to_owned());
        near.resize(30, String::new());
        assert_eq!(
            (every_row(&joined), stood(&joined)),
            (near, ((0, 4), "line 26".to_owned())),
            "after the search"
        );
        // A search being typed goes by the screen's own view, which
        // shows a match over a window with seven rows of nothing
        // under the last line: the window is filled.
        let (joined, _, _) = shown_in(TALKS, "end", TALL);
        joined.stand(true);
        joined.scroll(Move::Put(Put::Top));
        assert_eq!(every_row(&joined), twelve(27..=30, &["end"]), "after z t");
        let tries = Seek::Tries {
            said: "line 12".to_owned(),
            back: true,
        };
        assert_eq!(joined.seek(&tries), None, "a search still being typed");
        let rows = every_row(&joined);
        assert!(
            rows.contains(&"line 12".to_owned()) && rows.iter().all(|row| !row.is_empty()),
            "the window wasn't filled about the match: {rows:?}"
        );
    }

    #[test]
    fn a_last_line_the_screen_wrapped_is_followed_from_any_of_its_rows() {
        // The cell's last line begins a row above the screen's last
        // where the line is wider than it: k goes to that row, and
        // the cell is followed from there still.
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf '%050d' 7; read -r go; printf '\\nlater\\n%050d' 8; sleep 30";
        let (joined, _, _) = shown(script, "0007");
        joined.stand(true);
        joined.go(Motion::Up, 1);
        joined.go(Motion::LineStart, 1);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 4), "0".repeat(40)), 0)
        );
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's next lines", |joined| {
            row(joined, 5) == "0000000008"
        });
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 5), "0000000008".into()), 0)
        );
    }

    #[test]
    fn a_selection_on_the_cell_s_last_line_stays_on_its_lines_while_the_cell_goes_on() {
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.select(Span::Lines);
        told_until(&joined, "more");
        // The view goes on as far as puts the margin under it.
        assert_eq!(
            (stood(&joined), joined.back(), joined.picked()),
            (((3, 2), "end".into()), 2, Some(Picked::Lines(1)))
        );
        // From a row the cell's lines take the cursor off the top of,
        // where the screen stops it: the selection's end stays on its
        // line, and isn't brought to where the cursor was stopped.
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.select(Span::Lines);
        told_until(&joined, "more");
        assert_eq!(
            (stood(&joined), joined.back(), joined.picked()),
            (((3, 2), "line 29".into()), 4, Some(Picked::Lines(1)))
        );
        assert_eq!(copies(&joined).as_deref(), Some("line 29\n"));
    }

    #[test]
    fn lines_he_reads_on_the_cell_s_newest_are_under_him_still_once_it_has_drawn_them_again() {
        // As many lines again, and he's on the row he was on, with
        // the cursor on it and not at the top.
        let (joined, _, _) = shown(&format!("{REDRAWS} 30"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!(was, ((3, 3), "line 29".into()));
        told_until(&joined, "again");
        assert_eq!((stood(&joined), joined.back()), (was.clone(), 0));
        // A line more than there was, and what's shown is a line back.
        let (joined, _, _) = shown(&format!("{REDRAWS} 31"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        told_until(&joined, "again");
        assert_eq!((stood(&joined), joined.back()), (was, 1));
        // From the last line it's the cell's newest he's shown.
        let (joined, _, _) = shown(&format!("{REDRAWS} 31"), "end");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        told_until(&joined, "again");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 5), "again".into()), 0)
        );
    }

    /// A cell that says four hundred words in paragraphs of forty,
    /// eight to a row and a row of nothing after each, and told how
    /// many to a row clears what it drew with what scrolled off and
    /// says them again so: a session's talk, drawn again broken at
    /// its words for a window made another width. The words are
    /// numbered, and begin again from nought at every `$1`. One
    /// told `$2` under four hundred says only so many of them
    /// again and waits to be told once more, as a long talk is
    /// found half drawn.
    const WORDS: &str = "stty -echo; talk() { i=1; row=; n=0; while [ $i -le $3 ]; do \
                         row=\"$row word$((i % $2))\"; n=$((n+1)); \
                         if [ $n -eq $1 ]; then echo \"$row\"; row=; n=0; fi; \
                         if [ $((i % 40)) -eq 0 ]; then echo; fi; i=$((i+1)); done; }; \
                         again() { read -r by; printf '\\033[2J\\033[H\\033[3J'; \
                         talk $by $1 $2; }; \
                         said() { talk 8 $1 400; printf end; again $1 $2; \
                         if [ $2 -lt 400 ]; then printf half; again $1 400; fi; \
                         printf again; sleep 30; }; said";

    /// A window eighty squares wide, which holds eight words a row.
    const WIDE: Size = Size {
        columns: 80,
        ..TALL
    };

    /// The same made narrower than eight words.
    const NARROW: Size = Size {
        columns: 50,
        ..TALL
    };

    /// A cell saying `WORDS` in a wide window, the cursor `up` rows
    /// over its last line.
    fn worded(numbered: u32, up: u32) -> Joined {
        worded_to(numbered, 400, up)
    }

    /// The same, saying no more than `first` of its words the first
    /// time it says them again.
    fn worded_to(numbered: u32, first: u32, up: u32) -> Joined {
        let script = format!("{WORDS} {numbered} {first}");
        let (joined, _, _) = shown_in(&script, "end", WIDE);
        joined.stand(true);
        joined.go(Motion::Up, up);
        joined
    }

    /// A window with room for ten words a row.
    const WIDER: Size = Size {
        columns: 100,
        ..TALL
    };

    /// Tells the cell to say its words again `by` to a row, and
    /// looks once it has.
    fn said_again(joined: &Joined, by: u32) {
        said_until(joined, by, "again");
    }

    /// The same, of a cell that ends what it then says with `word`.
    fn said_until(joined: &Joined, by: u32, word: &str) {
        joined.write(format!("{by}\n").into_bytes());
        awaits(joined, "the cell never said its words again", |joined| {
            joined.lines(1).iter().any(|line| line.trim_end() == word)
        });
        joined.keep(Instant::now());
    }

    /// How many rows over the screen's last the cursor is.
    fn over_the_last(joined: &Joined) -> usize {
        let row = stood(joined).0.1;
        joined.back() + usize::from(joined.size().rows - 1 - row)
    }

    #[test]
    fn a_window_made_another_width_leaves_the_cursor_on_what_he_read() {
        let mut joined = worded(1000, 20);
        let was = stood(&joined);
        assert_eq!(
            was.1,
            " word273 word274 word275 word276 word277 word278 word279 word280"
        );
        // The screen breaks every row in two, and the cursor is on
        // the first half of his, on the row of the window it was on.
        joined.resize(NARROW);
        let narrow = stood(&joined);
        assert_eq!(
            narrow.1,
            " word273 word274 word275 word276 word277 word278 w"
        );
        assert_eq!(narrow.0.1, was.0.1, "the row of the window he's on");
        // And the cell says its words again five to a row: his row's
        // first word is then the third of another.
        said_again(&joined, 5);
        let again = stood(&joined);
        assert_eq!(again.1, " word271 word272 word273 word274 word275");
        assert_eq!(again.0.1, was.0.1, "the row of the window he's on");
        // What his rows read is taken as it is there, for a talk
        // drawn again later to find him by.
        let reads = format!("{:?}", read::taken(&joined.screen.lock()));
        assert_eq!(format!("{:?}", *joined.read()), reads);
        // A key goes from there, and no later look takes it back.
        joined.go(Motion::Up, 1);
        joined.keep(Instant::now());
        assert_eq!(stood(&joined).1, " word266 word267 word268 word269 word270");
    }

    #[test]
    fn a_window_made_another_width_finds_his_among_rows_that_read_the_same() {
        // Every paragraph reads as the one before it, and his is the
        // seventh: twenty rows over the last, and thirty once each
        // has eight rows where it had five.
        let mut joined = worded(40, 20);
        let was = stood(&joined);
        assert_eq!(
            was.1,
            " word33 word34 word35 word36 word37 word38 word39 word0"
        );
        assert_eq!(over_the_last(&joined), 20);
        joined.resize(NARROW);
        let narrow = over_the_last(&joined);
        // A cursor the cell's drawing leaves a paragraph up, on the
        // row that reads as his, is on the sixth: he's put back.
        joined.screen.lock().vi_mode_cursor.point.line.0 -= 10;
        assert_eq!(over_the_last(&joined), narrow, "the seventh is his");
        said_again(&joined, 5);
        assert_eq!(stood(&joined).1, " word31 word32 word33 word34 word35");
        assert_eq!(over_the_last(&joined), 30);
        // Half the talk drawn, five paragraphs of it, none is the
        // seventh: he's on none of them, and known to be on none.
        let mut joined = worded_to(40, 200, 20);
        joined.resize(NARROW);
        let put = |joined: &Joined| joined.rewrapped().as_ref().and_then(|was| was.found);
        assert_eq!(
            (over_the_last(&joined), put(&joined).is_some()),
            (narrow, true)
        );
        said_until(&joined, 5, "half");
        assert_eq!(put(&joined), None);
        said_again(&joined, 5);
        assert_eq!(over_the_last(&joined), 30);
    }

    #[test]
    fn a_window_made_wider_leaves_the_cursor_on_what_he_read() {
        let mut joined = worded(1000, 20);
        let was = stood(&joined);
        // The screen joins no rows the cell ended, and his is as it
        // was until the cell says its words again ten to a row.
        joined.resize(WIDER);
        assert_eq!(stood(&joined), was);
        said_again(&joined, 10);
        let again = stood(&joined);
        assert_eq!(
            again.1,
            " word271 word272 word273 word274 word275 word276 word277 word278 word279 word280"
        );
        assert_eq!(again.0.1, was.0.1, "the row of the window he's on");
    }

    #[test]
    fn a_window_made_another_width_twice_before_the_cell_draws_finds_him_by_the_first() {
        // A window dragged is made many widths, each before the cell
        // has drawn for the last.
        let mut joined = worded(1000, 20);
        joined.resize(NARROW);
        joined.resize(Size {
            columns: 40,
            ..TALL
        });
        assert_eq!(stood(&joined).1, " word273 word274 word275 word276 word277");
        said_again(&joined, 4);
        assert_eq!(stood(&joined).1, " word273 word274 word275 word276");
        // And one made another width again while the cell has drawn
        // only half its talk for the last, his line not among it:
        // the cursor is then on nothing of his to be found by.
        let mut joined = worded_to(1000, 200, 20);
        joined.resize(NARROW);
        said_until(&joined, 5, "half");
        assert_eq!(stood(&joined).1, " word156 word157 word158 word159 word160");
        joined.resize(Size {
            columns: 40,
            ..TALL
        });
        said_again(&joined, 4);
        assert_eq!(stood(&joined).1, " word273 word274 word275 word276");
    }

    #[test]
    fn a_window_made_another_width_leaves_a_cursor_between_paragraphs_there() {
        // A row of nothing is told by the row under it, the next
        // paragraph's first.
        let mut joined = worded(1000, 19);
        assert_eq!(
            (stood(&joined).1, over_the_last(&joined)),
            (String::new(), 19)
        );
        // The fifteen rows of words under him are each two now.
        joined.resize(NARROW);
        assert_eq!(
            (stood(&joined).1, over_the_last(&joined)),
            (String::new(), 34)
        );
        said_again(&joined, 5);
        assert_eq!(
            (stood(&joined).1, over_the_last(&joined)),
            (String::new(), 28)
        );
    }

    #[test]
    fn a_window_made_another_width_is_followed_from_the_last_line() {
        let mut joined = worded(1000, 0);
        joined.go(Motion::Left, 1);
        joined.resize(NARROW);
        // The window looks as it's made another size, before the
        // cell has heard of it.
        joined.keep(Instant::now());
        said_again(&joined, 5);
        assert_eq!((stood(&joined).1, joined.back()), ("again".into(), 0));
    }

    #[test]
    fn a_window_made_another_width_long_ago_finds_him_by_nothing_of_then() {
        let mut joined = worded(1000, 20);
        joined.resize(NARROW);
        // As long as a cell is given to draw its talk again, and
        // one that then does is a cell that has begun anew.
        joined.keep(Instant::now() + REDRAWN);
        said_again(&joined, 5);
        let read = stood(&joined).1;
        assert!(!read.contains("word273"), "he was put on {read:?}");
    }

    #[test]
    fn a_window_made_another_width_long_after_the_last_finds_him_by_where_he_is() {
        // His line not among the half the cell drew for the first
        // width, he's where the cell left him, and no look since:
        // it's by that row that a window made another width as long
        // after as a cell is given to draw finds him.
        let mut joined = worded_to(1000, 200, 20);
        joined.resize(NARROW);
        said_until(&joined, 5, "half");
        let mut sought = joined.rewrapped();
        let was = sought.as_mut().expect("he's looked for still");
        was.at = was.at.checked_sub(REDRAWN).expect("a clock run so long");
        drop(sought);
        joined.resize(Size {
            columns: 40,
            ..TALL
        });
        said_again(&joined, 4);
        assert_eq!(stood(&joined).1, " word153 word154 word155 word156");
    }

    #[test]
    fn a_key_pressed_before_the_cell_has_drawn_his_line_again_leaves_him_looked_for() {
        // Half its talk drawn and his line not among it, the cursor
        // is on nothing of his, and a key moves it over nothing of
        // his: he's put on his line all the same once it's there.
        let mut joined = worded_to(1000, 200, 20);
        joined.resize(NARROW);
        said_until(&joined, 5, "half");
        joined.go(Motion::Up, 1);
        said_again(&joined, 5);
        assert_eq!(stood(&joined).1, " word271 word272 word273 word274 word275");
    }

    #[test]
    fn a_window_made_narrower_and_shorter_shows_his_line_on_its_last_row() {
        // Three rows over the last he's on the window's ninth row,
        // and a window of six has none: its last is the nearest.
        let mut joined = worded(1000, 3);
        let was = stood(&joined);
        assert_eq!(
            (was.0.1, was.1.as_str()),
            (
                8,
                " word385 word386 word387 word388 word389 word390 word391 word392"
            )
        );
        joined.resize(Size { rows: 6, ..NARROW });
        let narrow = stood(&joined);
        assert_eq!(
            (narrow.0.1, narrow.1.as_str()),
            (5, " word385 word386 word387 word388 word389 word390 w")
        );
    }

    #[test]
    fn a_window_made_another_height_or_under_a_search_being_typed_keeps_no_letters() {
        // Another height breaks no row anew: the count finds him.
        let mut joined = worded(1000, 20);
        joined.resize(Size { rows: 8, ..WIDE });
        assert!(joined.rewrapped().is_none(), "a window made shorter");
        // And a search being typed begins where he is.
        let mut joined = worded(1000, 20);
        let tries = Seek::Tries {
            said: "word100".to_owned(),
            back: true,
        };
        assert_eq!(joined.seek(&tries), None);
        joined.resize(NARROW);
        assert!(joined.rewrapped().is_none(), "a search being typed");
    }

    /// A cell that says thirty numbered lines and, told to, clears
    /// them and says twenty-five again, the last with no line under
    /// it yet; told again it goes on with two more.
    const ENDS_ON_HIS: &str = "stty -echo; say() { i=1; while [ $i -lt $1 ]; do \
                               echo a line numbered $i; i=$((i+1)); done; \
                               printf 'a line numbered %s' $1; }; say 30; printf '\\nend'; \
                               read -r go; printf '\\033[2J\\033[H\\033[3J'; say 25; \
                               read -r go; printf '\\nmore\\nagain'; sleep 30";

    #[test]
    fn a_talk_half_drawn_that_ends_on_his_line_doesn_t_have_him_follow_it() {
        let (mut joined, _, _) = shown_in(ENDS_ON_HIS, "end", WIDE);
        joined.stand(true);
        joined.go(Motion::Up, 6);
        assert_eq!(stood(&joined).1, "a line numbered 25");
        joined.resize(NARROW);
        said_until(&joined, 0, "a line numbered 25");
        assert_eq!(stood(&joined).1, "a line numbered 25");
        // The cell goes on, and is looked at next once the time a
        // cell is given to draw its talk again has gone by.
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell never went on", |joined| {
            joined
                .lines(1)
                .iter()
                .any(|line| line.trim_end() == "again")
        });
        joined.keep(Instant::now() + REDRAWN);
        assert_eq!(stood(&joined).1, "a line numbered 25");
    }

    /// A cell that draws more lines than the screen keeps and, told
    /// to, clears them all and draws them again, and told again goes
    /// on with two lines more.
    const FILLS_AGAIN: &str = "stty -echo; lines() { i=1; while [ $i -le 10010 ]; do \
                               echo line $i; i=$((i+1)); done; }; lines; printf end; \
                               read -r go; printf '\\033[2J\\033[H\\033[3J'; lines; \
                               printf again; read -r go; echo; echo more; printf last; \
                               sleep 30";

    /// A cell that draws more lines than the screen keeps and, told
    /// to, clears them all and draws all but the last two hundred
    /// and fifty again, more than the screen keeps still; told again
    /// it draws those, and told once more goes on with two lines
    /// more.
    const FILLS_IN_TWO: &str = "stty -echo; lines() { i=$1; while [ $i -le $2 ]; do \
                                echo line $i; i=$((i+1)); done; }; lines 1 10300; \
                                printf end; read -r go; printf '\\033[2J\\033[H\\033[3J'; \
                                lines 1 10050; printf part; read -r go; printf '\\r\\033[K'; \
                                lines 10051 10300; printf again; read -r go; echo; \
                                echo more; printf last; sleep 30";

    #[test]
    fn past_what_the_screen_keeps_a_talk_the_window_sees_half_drawn_again_is_shown_to_its_end() {
        // The window looks whenever the cell has written, and so at a
        // talk partly drawn again, the screen full and his rows not
        // yet on it: what's drawn after that look isn't lines added
        // under lines he reads.
        let (joined, _, _) = shown(FILLS_IN_TWO, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!(was, ((3, 3), "line 10299".into()));
        told_until(&joined, "part");
        let cleared = Instant::now();
        joined.keep(cleared);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 3), "line 10049".into()), 0),
            "on a talk half drawn"
        );
        // His rows drawn, he's on them, and what the cell goes on
        // with is added under them.
        told_until(&joined, "again");
        joined.keep(cleared);
        assert_eq!((stood(&joined), joined.back()), (was.clone(), 0));
        told_until(&joined, "last");
        assert_eq!((stood(&joined), joined.back()), (was, 2));
    }

    #[test]
    fn past_what_the_screen_keeps_a_key_pressed_as_a_talk_is_drawn_again_isn_t_held_there() {
        // Full again, the screen may yet be part-way through the
        // talk: a key pressed then moves him over what's drawn so
        // far, and his rows are looked for no more, which would take
        // the key back. He's left on the talk's newest as the rest is
        // drawn: a row back from it, where the margin over his cursor
        // took the view.
        let (joined, _, _) = shown(FILLS_IN_TWO, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        told_until(&joined, "part");
        joined.go(Motion::Up, 1);
        // And another once the window has looked, as it does between
        // any two.
        joined.keep(Instant::now());
        joined.go(Motion::Up, 1);
        told_until(&joined, "again");
        joined.keep(Instant::now());
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 10297".into()), 1)
        );
    }

    #[test]
    fn past_what_the_screen_keeps_a_key_pressed_once_a_talk_is_drawn_again_goes_from_his_line() {
        // His rows found as the key's own look finds the talk drawn
        // again, the key goes from them, and what the cell adds is
        // added under the lines it left him on.
        let (joined, _, _) = shown(FILLS_AGAIN, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        told_until(&joined, "again");
        joined.go(Motion::Up, 1);
        joined.keep(Instant::now());
        joined.go(Motion::Up, 1);
        told_until(&joined, "last");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 10007".into()), 3)
        );
    }

    #[test]
    fn past_what_the_screen_keeps_a_key_isn_t_taken_back_once_his_rows_are_found() {
        // Drawn again in fewer lines than the screen keeps, the talk
        // is one whose lines can be counted: found on his rows by
        // the key's own look, he's owed none, and the next look
        // leaves him where the key did.
        let script = "stty -echo; lines() { i=$1; while [ $i -le 10010 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines 1; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; lines 5001; printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        told_until(&joined, "again");
        joined.go(Motion::Up, 1);
        joined.keep(Instant::now());
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 10008".into()), 0)
        );
    }

    #[test]
    fn past_what_the_screen_keeps_a_view_that_s_back_stays_so_over_a_full_screen_program() {
        // Its screen isn't a talk drawn again: his lines are under
        // it, and held with what the cell wrote on leaving it.
        let script = "stty -echo; i=1; while [ $i -le 10010 ]; do echo line $i; i=$((i+1)); \
                      done; printf end; read -r go; printf '\\033[?1049h\\033[Hother'; \
                      read -r go; printf '\\033[?1049l'; echo; echo more; printf last; \
                      sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        assert_eq!(joined.back(), 5, "the view isn't back");
        told_until(&joined, "other");
        joined.keep(Instant::now());
        told_until(&joined, "last");
        joined.keep(Instant::now());
        assert_eq!(joined.back(), 7, "the view left his lines");
    }

    #[test]
    fn past_what_the_screen_keeps_a_view_that_was_back_is_on_the_newest_of_a_talk_drawn_again() {
        // Seen part-way by the window, as a talk that long is: the
        // rest of it isn't counted as lines added under where the
        // first look found him.
        let script = "stty -echo; lines() { i=1; while [ $i -le $1 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines 10010; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; lines 100; printf part; read -r go; \
                      echo; lines 200; printf more; read -r go; echo; lines 10010; \
                      printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        assert_eq!(joined.back(), 5, "the view isn't back");
        told_until(&joined, "part");
        let cleared = Instant::now();
        joined.keep(cleared);
        assert_eq!(joined.back(), 0, "the view left the cell's newest");
        // A key pressed meanwhile moves him over it, and he's left
        // as near its newest as the rest is drawn.
        joined.scroll(Move::Lines(2));
        told_until(&joined, "more");
        joined.keep(cleared);
        assert_eq!(joined.back(), 2, "the view was held on lines drawn again");
        told_until(&joined, "again");
        joined.keep(cleared);
        assert_eq!(joined.back(), 2, "the view was held on lines drawn again");
    }

    #[test]
    fn a_cell_followed_again_once_a_selection_on_its_last_line_is_put_out() {
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.select(Span::Lines);
        joined.unselect();
        told_until(&joined, "more");
        // Normal's cursor is back on the last letter of the line he
        // selected, from the square past it the cell's own stood on.
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 5), "more".into()), 0)
        );
    }

    #[test]
    fn a_cell_followed_again_once_it_draws_over_a_selection_on_its_last_line() {
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; printf '\\r\\033[Kanew'; read -r go; echo; \
                      echo more; printf last; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.select(Span::Lines);
        joined.write(b"\n".to_vec());
        awaits(&joined, "the selection stayed", |joined| {
            joined.picked().is_none()
        });
        // The window's look finds it gone, and no key says so.
        joined.keep(Instant::now());
        told_until(&joined, "last");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 5), "last".into()), 0)
        );
    }

    #[test]
    fn a_screen_nothing_has_scrolled_off_holds_his_lines_from_the_first_that_does() {
        let script = "stty -echo; echo one; echo two; printf end; read -r go; echo; i=1; \
                      while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; printf more; \
                      sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 1);
        told_until(&joined, "more");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 1), "two".into()), 28)
        );
    }

    #[test]
    fn past_what_the_screen_keeps_the_cursor_keeps_its_row_and_the_last_line_is_followed() {
        // No count says where his lines are in a talk drawn again
        // past what the screen keeps: his rows are found by what
        // they read, and the cursor isn't taken to the top.
        let (joined, _, _) = shown(FILLS_AGAIN, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!(was, ((3, 3), "line 10009".into()));
        told_until(&joined, "again");
        assert_eq!((stood(&joined), joined.back()), (was, 0));
        joined.scroll(Move::Bottom);
        told_until(&joined, "last");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 5), "last".into()), 0)
        );
    }

    #[test]
    fn the_cell_s_newest_is_followed_through_a_cell_that_draws_fewer_lines_again() {
        // Following asks no count of lines, so nothing is waited for:
        // he's on the last row of what the cell has drawn at once,
        // and still once the wait for a view's lines has run out.
        let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        told_until(&joined, "again");
        let cleared = Instant::now();
        joined.keep(cleared);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 5), "again".into()), 0)
        );
        joined.keep(cleared + REDRAWN);
        told_until(&joined, "grown");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((2, 5), "grown".into()), 0)
        );
        // And a key pressed meanwhile goes from the cell's newest.
        let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        told_until(&joined, "again");
        joined.scroll(Move::Half { back: true });
        let was = stood(&joined);
        assert_eq!((&was, joined.back()), (&((2, 2), "line 15".into()), 3));
        told_until(&joined, "grown");
        assert_eq!((stood(&joined), joined.back()), (was, 43));
    }

    #[test]
    fn a_cell_that_fills_what_the_screen_keeps_while_he_reads_leaves_him_on_his_lines() {
        // The screen says of no line past that that it scrolled off,
        // and counts each all the same for a view it holds.
        let script = "stty -echo; i=1; while [ $i -le 10000 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; echo; i=1; while [ $i -le 30 ]; do echo more $i; \
                      i=$((i+1)); done; printf last; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        assert_eq!(stood(&joined), ((3, 3), "line 9999".into()));
        told_until(&joined, "last");
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 2), "line 9999".into()), 30)
        );
    }

    #[test]
    fn past_what_the_screen_keeps_a_selection_s_end_and_the_cursor_go_with_its_lines() {
        let script = "stty -echo; i=1; while [ $i -le 10010 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; echo; echo more; printf last; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.select(Span::Lines);
        told_until(&joined, "last");
        assert_eq!(
            (stood(&joined), joined.back(), joined.picked()),
            (((3, 2), "line 10009".into()), 1, Some(Picked::Lines(1)))
        );
        assert_eq!(copies(&joined).as_deref(), Some("line 10009\n"));
    }

    #[test]
    fn a_cell_that_gives_back_the_screen_it_took_is_shown_at_its_newest() {
        // Where he stood on a full-screen program's screen says
        // nothing of the lines the cell's own holds.
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf 'end\\033[?1049h\\033[Hother'; read -r go; \
                      printf '\\033[?1049l'; sleep 30";
        let (joined, _, _) = shown(script, "other");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        assert_eq!(stood(&joined), ((4, 0), "other".into()));
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's own screen", |joined| {
            !joined.mode().contains(TermMode::ALT_SCREEN)
        });
        assert_eq!((row(&joined, 5), joined.back()), ("end".into(), 0));
    }

    #[test]
    fn a_view_that_s_where_it_was_is_asked_nothing_more_of_the_screen() {
        // The screen tells the window each time its view is asked to
        // move, and the window looks again at every word of the
        // screen's: asked at each look, it would never rest.
        let (tell, told) = mpsc::channel();
        let words = ["sh".to_owned(), "-c".to_owned(), TALKS.to_owned()];
        let joined = Joined::start(&words, SIZE, move |event| {
            let _ = tell.send(event);
        })
        .expect("a shell joins");
        awaits(&joined, "the cell's talk", |joined| row(joined, 5) == "end");
        joined.stand(true);
        // As far up as has the margin under him, so that no line the
        // cell adds takes the view on.
        joined.go(Motion::Up, 3);
        let asked = || {
            told.try_iter()
                .filter(|event| matches!(event, Event::MouseCursorDirty))
                .count()
        };
        asked();
        // On the cell's newest, which it's held on at every look.
        stood(&joined);
        joined.keep(Instant::now());
        assert_eq!(asked(), 0, "a view on the cell's newest was asked to move");
        // The screen held it on its lines itself, and what's shown
        // is as it was.
        told_until(&joined, "more");
        stood(&joined);
        assert_eq!(joined.back(), 5, "the view wasn't held");
        assert_eq!(asked(), 0, "a view the screen held was asked to move");
        stood(&joined);
        joined.keep(Instant::now());
        assert_eq!(asked(), 0, "the view was asked to move from where it is");
        // And none following the cell's newest from its last line.
        joined.scroll(Move::Bottom);
        assert_ne!(asked(), 0, "the view moved and the screen didn't say so");
        told_until(&joined, "most");
        stood(&joined);
        joined.keep(Instant::now());
        assert_eq!(asked(), 0, "a view that follows was asked to move");
    }

    /// What a row of the cell's screen reads now.
    fn row(joined: &Joined, row: u16) -> String {
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        joined.draw(&mut frame);
        frame.row_text(row)
    }

    #[test]
    fn the_window_s_own_cursor_goes_where_the_cell_s_goes_until_a_key_moves_it() {
        // A cell opened with the keys the window's has drawn nothing
        // when the window first stands on it.
        let script = "stty -echo; printf go; read -r go; printf '\\none\\ntwo'; \
                      read -r go; printf '\\nthree'; read -r go; printf '\\nfour'; sleep 30";
        let (joined, _, _) = shown(script, "go");
        joined.stand(true);
        assert_eq!(stood(&joined).0, (2, 0));
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's words", |joined| {
            row(joined, 2) == "two"
        });
        joined.stand(true);
        assert_eq!(
            stood(&joined),
            ((3, 2), "two".into()),
            "the block was left where the cell's cursor first stood"
        );
        // Once a key has moved it, it's his, wherever the cell's goes.
        joined.go(Motion::Up, 1);
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's next words", |joined| {
            row(joined, 3) == "three"
        });
        joined.stand(true);
        assert_eq!(stood(&joined), ((2, 1), "one".into()));
        // And the cell's again once the keys have been the cell's.
        joined.stand(false);
        joined.stand(true);
        assert_eq!(stood(&joined), ((5, 3), "three".into()));
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's last words", |joined| {
            row(joined, 4) == "four"
        });
        joined.stand(true);
        assert_eq!(stood(&joined), ((4, 4), "four".into()));
    }

    #[test]
    fn an_end_of_the_screen_that_holds_nothing_is_gone_to_at_its_first_square() {
        let (joined, _, _) = shown("printf '\\nmiddle\\n'; sleep 30", "middle");
        joined.stand(true);
        joined.scroll(Move::Top);
        // It's his there, as after any key that moved it.
        joined.stand(true);
        assert_eq!(stood(&joined), ((0, 0), String::new()));
        joined.scroll(Move::Bottom);
        assert_eq!(stood(&joined), ((0, 5), String::new()));
    }

    #[test]
    fn the_window_s_own_cursor_stays_on_a_screen_the_cell_takes_in_place_of_its_own() {
        type Key = fn(&Joined);
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; printf '\\033[?1049h\\033[Hother'; sleep 30";
        // Whatever reads the cursor first once the screen is taken:
        // a key that moves it, one that pages or puts its line at a
        // row, one that copies its line, or the next frame.
        let firsts: [Key; 7] = [
            |joined| joined.go(Motion::LineEnd, 1),
            |joined| drop(joined.operated(Taken::Lines, 1)),
            |joined| joined.point(0, 0),
            |joined| joined.scroll(Move::Half { back: true }),
            |joined| joined.scroll(Move::Screens(1)),
            |joined| joined.scroll(Move::Put(Put::Top)),
            |joined| drop(row(joined, 0)),
        ];
        // From the oldest line, and from one part of the way back to
        // it, where nothing else puts him back on a line.
        let starts: [(Key, usize); 2] = [
            (|joined| joined.scroll(Move::Top), 25),
            (|joined| joined.go(Motion::Up, 20), 17),
        ];
        for (first, (start, back)) in firsts
            .into_iter()
            .flat_map(|first| starts.map(|at| (first, at)))
        {
            let (joined, _, _) = shown(script, "end");
            joined.stand(true);
            start(&joined);
            assert_eq!(joined.back(), back, "the view isn't back where it was sent");
            // The screen a full-screen program takes holds nothing
            // that scrolled off: the line the cursor stood on is gone.
            joined.write(b"\n".to_vec());
            awaits(&joined, "the cell's other screen", |joined| {
                joined.mode().contains(TermMode::ALT_SCREEN)
            });
            first(&joined);
            awaits(&joined, "the other screen's words", |joined| {
                row(joined, 0) == "other"
            });
            joined.go(Motion::LineEnd, 1);
            assert_eq!(stood(&joined), ((4, 0), "other".into()));
        }
    }

    /// A cell that draws as a live pi does: on its other screen, nine
    /// rows of its talk over a row of nothing and the row it's typed
    /// at, all drawn again in place with the talk as many lines on as
    /// it's told, or back where that's fewer than none. Told a second
    /// number, its lines read alike every so many from then on.
    const DRAWS_OVER: &str = "stty -echo; printf '\\033[?1049h'; n=1; m=1000; \
                              draw() { printf '\\033[H'; i=0; while [ $i -lt 9 ]; do \
                              printf '\\033[2Ksaid %d\\r\\n' $(((n+i)%m)); i=$((i+1)); done; \
                              printf '\\033[2K\\r\\n\\033[2Ktyped here'; }; \
                              draw; while read -r by of; do n=$((n+by)); m=${of:-$m}; \
                              draw; done";

    /// Tells such a cell to draw its talk as many lines on as `told`
    /// says, and looks once its last row of talk reads `last`.
    fn drawn_on(joined: &Joined, told: &str, last: &str) {
        joined.write(format!("{told}\n").into_bytes());
        awaits(joined, "the cell never drew its talk on", |joined| {
            let mut frame = Frame::new(TALL.columns, TALL.rows);
            joined.draw(&mut frame);
            frame.row_text(8) == last
        });
        joined.keep(Instant::now());
    }

    #[test]
    fn the_window_s_own_cursor_goes_with_its_text_on_a_screen_the_cell_draws_over() {
        let (joined, _, _) = shown_in(DRAWS_OVER, "typed here", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 5);
        assert_eq!(stood(&joined), ((5, 5), "said 6".into()));
        // The talk goes two lines on, drawn over the rows it was on:
        // his line is two rows up, and the cursor with it.
        drawn_on(&joined, "2", "said 11");
        assert_eq!(stood(&joined), ((5, 3), "said 6".into()));
        // Gone off the screen's top, his line is on no row: the
        // cursor stays where it is, and a key goes from there.
        drawn_on(&joined, "4", "said 15");
        assert_eq!(stood(&joined), ((5, 3), "said 10".into()));
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined), ((6, 4), "said 11".into()));
        // Text the cell draws where it was is where he's left.
        joined.go(Motion::Down, 6);
        assert_eq!(stood(&joined), ((9, 10), "typed here".into()));
        drawn_on(&joined, "1", "said 16");
        assert_eq!(stood(&joined), ((9, 10), "typed here".into()));
    }

    #[test]
    fn the_window_s_own_cursor_goes_down_with_text_the_cell_draws_lower() {
        let (joined, _, _) = shown_in(DRAWS_OVER, "typed here", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 5);
        drawn_on(&joined, "3", "said 12");
        assert_eq!(stood(&joined), ((5, 2), "said 6".into()));
        // The cell goes back through its own talk, as a session he
        // scrolls does: his line is drawn two rows lower, and the
        // cursor goes down with it as it went up.
        drawn_on(&joined, "-2", "said 10");
        assert_eq!(stood(&joined), ((5, 4), "said 6".into()));
        // A line of his that left the screen and is drawn on it
        // again has him back on it, from the row he was left on: no
        // key of his said he'd gone anywhere else.
        drawn_on(&joined, "6", "said 16");
        assert_eq!(stood(&joined), ((5, 4), "said 12".into()));
        drawn_on(&joined, "-5", "said 11");
        assert_eq!(stood(&joined), ((5, 3), "said 6".into()));
    }

    /// A cell that draws as a live pi does while a line of its talk
    /// is being written: as `DRAWS_OVER` does, but for rows of more
    /// letters, the last of them cut to as many as it's told.
    const WRITES_ON: &str = "stty -echo; printf '\\033[?1049h'; n=1; on=99; \
                             draw() { printf '\\033[H'; i=0; while [ $i -lt 9 ]; do \
                             cut=99; [ $i -eq 8 ] && cut=$on; \
                             printf \"\\033[2K%.${cut}s\\r\\n\" \"a line that says $((n+i))\"; \
                             i=$((i+1)); done; printf '\\033[2K\\r\\n\\033[2Ktyped here'; }; \
                             draw; while read -r by on; do n=$((n+by)); draw; done";

    #[test]
    fn a_line_the_cell_is_still_writing_takes_the_window_s_own_cursor_with_it() {
        let (joined, _, _) = shown_in(WRITES_ON, "typed here", TALL);
        joined.stand(true);
        // The last line of the talk is half written as he goes onto
        // it, and written on where it is.
        drawn_on(&joined, "0 14", "a line that sa");
        joined.go(Motion::Up, 2);
        assert_eq!(stood(&joined), ((10, 8), "a line that sa".into()));
        drawn_on(&joined, "0 99", "a line that says 9");
        assert_eq!(stood(&joined), ((10, 8), "a line that says 9".into()));
        // Whole, it's drawn a row up as the next is begun under it:
        // no row reads as his did, and he's on it by what it read.
        drawn_on(&joined, "1 6", "a line");
        assert_eq!(stood(&joined), ((10, 7), "a line that says 9".into()));
        drawn_on(&joined, "2 99", "a line that says 12");
        assert_eq!(stood(&joined), ((10, 5), "a line that says 9".into()));
    }

    #[test]
    fn rows_that_read_as_his_in_more_places_than_one_have_him_on_the_nearest() {
        let (joined, _, _) = shown_in(DRAWS_OVER, "typed here", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 5);
        // Every third line of the talk reads alike from here on.
        drawn_on(&joined, "0 3", "said 0");
        joined.go(Motion::Down, 1);
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined), ((5, 5), "said 0".into()));
        assert_eq!(row(&joined, 2), "said 0");
        // A line on, three rows of the screen read as his did: the
        // one a row up is his own, and the others are three rows off.
        drawn_on(&joined, "1", "said 1");
        assert_eq!(stood(&joined), ((5, 4), "said 0".into()));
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

    /// The colours a test lights matches in: two grounds the cell's
    /// own words aren't drawn on.
    fn lights() -> Lit {
        Lit {
            found: Style::inked(Color::Black).on(Color::DarkYellow),
            current: Style::inked(Color::Black).on(Color::DarkRed),
            selected: Color::DarkBlue,
            folded: Style::inked(Color::DarkGrey),
        }
    }

    /// Squares of the screen, each by its column and row.
    type Squares = Vec<(u16, u16)>;

    /// The squares lit as a match, and as the one the cursor is on.
    fn lit(joined: &Joined) -> (Squares, Squares) {
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        joined.draw(&mut frame);
        let lights = lights();
        joined.light(&mut frame, &lights);
        let squares = (0..SIZE.rows).flat_map(|row| (0..SIZE.columns).map(move |col| (col, row)));
        let grounded = |ground: Color| {
            squares
                .clone()
                .filter(|(column, row)| frame.get(*column, *row).style.ground == ground)
                .collect()
        };
        (
            grounded(lights.found.ground),
            grounded(lights.current.ground),
        )
    }

    #[test]
    fn a_search_takes_the_cursor_match_by_match_and_lights_each_where_it_shows() {
        let script = "printf 'one two\\ntwo \\033[4mone\\033[0m\\none end'; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        let kept = Seek::Keeps {
            said: "one".to_owned(),
            back: false,
        };
        // From the cell's own cursor, after the last, it goes round.
        assert_eq!(joined.seek(&kept), Some(Found::At(Some(End::Bottom))));
        assert_eq!(stood(&joined), ((0, 0), "one two".into()));
        assert_eq!(joined.found(), Some(Place { nth: 1, of: 3 }));
        let (found, current) = lit(&joined);
        assert_eq!(current, [(0, 0), (1, 0), (2, 0)]);
        assert_eq!(found, [(4, 1), (5, 1), (6, 1), (0, 2), (1, 2), (2, 2)]);
        // A square lit keeps the line the cell drew under it.
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        joined.draw(&mut frame);
        joined.light(&mut frame, &lights());
        assert_eq!(frame.get(4, 1).style.under, Under::Single);
        let again = |turned: bool| Seek::Again { turned, times: 1 };
        assert_eq!(joined.seek(&again(false)), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (4, 1));
        assert_eq!(joined.found(), Some(Place { nth: 2, of: 3 }));
        assert_eq!(lit(&joined).1, [(4, 1), (5, 1), (6, 1)]);
        assert_eq!(joined.seek(&again(true)), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (0, 0));
        // Off the match no place is said, and the matches stay lit
        // until they're put out.
        joined.go(Motion::Down, 1);
        assert_eq!(joined.found(), None);
        assert_eq!(lit(&joined).0.len(), 9);
        assert_eq!(joined.seek(&Seek::Unlights), None);
        assert_eq!(lit(&joined), (vec![], vec![]));
    }

    #[test]
    fn star_seeks_the_word_under_the_cursor_whole_and_hash_seeks_it_back() {
        let script = "printf 'one two\\ntones one\\n\\none end'; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        let word = |back: bool, times: u32| Seek::Word { back, times };
        // The cell's own cursor is past the last word of its line.
        assert_eq!(joined.seek(&word(false, 1)), Some(Found::Wordless));
        assert_eq!(stood(&joined).0, (7, 3));
        assert_eq!(lit(&joined), (vec![], vec![]));
        // From inside a word it's sought from the word's start, and
        // the one in `tones` is none of its matches.
        joined.go(Motion::WordBack, 2);
        joined.go(Motion::Right, 1);
        let round = Some(Found::At(Some(End::Bottom)));
        assert_eq!(joined.seek(&word(false, 1)), round);
        assert_eq!(stood(&joined).0, (0, 0));
        assert_eq!(joined.found(), Some(Place { nth: 1, of: 3 }));
        let (found, current) = lit(&joined);
        assert_eq!(current, [(0, 0), (1, 0), (2, 0)]);
        assert_eq!(found, [(6, 1), (7, 1), (8, 1), (0, 3), (1, 3), (2, 3)]);
        // A count goes that many on.
        assert_eq!(joined.seek(&word(false, 2)), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (0, 3));
        // `#` seeks it back, and `n` after it goes back again.
        assert_eq!(joined.seek(&word(true, 1)), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (6, 1));
        let again = Seek::Again {
            turned: false,
            times: 1,
        };
        assert_eq!(joined.seek(&again), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (0, 0));
    }

    #[test]
    fn g_star_seeks_the_word_under_the_cursor_inside_longer_ones_and_g_hash_back() {
        let script = "printf 'one two\\ntones one\\n\\none end'; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        let part = |back: bool, times: u32| Seek::Part { back, times };
        // The cell's own cursor is past the last word of its line.
        assert_eq!(joined.seek(&part(false, 1)), Some(Found::Wordless));
        // From the word's start, and the one in `tones` is a match.
        joined.go(Motion::WordBack, 2);
        let round = Some(Found::At(Some(End::Bottom)));
        assert_eq!(joined.seek(&part(false, 1)), round);
        assert_eq!(stood(&joined).0, (0, 0));
        assert_eq!(joined.found(), Some(Place { nth: 1, of: 4 }));
        // A count goes that many on, past the one in `tones`.
        assert_eq!(joined.seek(&part(false, 2)), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (6, 1));
        // `g#` seeks it back, and `n` after it goes back again.
        assert_eq!(joined.seek(&part(true, 1)), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (1, 1));
        let again = Seek::Again {
            turned: false,
            times: 1,
        };
        assert_eq!(joined.seek(&again), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (0, 0));
    }

    #[test]
    fn star_over_a_selection_seeks_what_s_selected_wherever_it_is_and_hash_seeks_it_back() {
        let script = "printf 'one two\\ntones one\\n\\none end'; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        let picked = |back: bool, times: u32| Seek::Picked { back, times };
        // With nothing selected there's nothing to seek.
        assert_eq!(joined.seek(&picked(false, 1)), Some(Found::Wordless));
        // The first two letters of the last line's `one`, sought on
        // from the cursor at their end and round the screen's.
        joined.go(Motion::WordBack, 2);
        joined.select(Span::Letters);
        joined.go(Motion::Right, 1);
        let round = Some(Found::At(Some(End::Bottom)));
        assert_eq!(joined.seek(&picked(false, 1)), round);
        joined.unselect();
        assert_eq!(stood(&joined).0, (0, 0));
        assert_eq!(joined.found(), Some(Place { nth: 1, of: 4 }));
        // They're found in a longer word too, which a word sought by
        // `*` in normal isn't, and `n` goes on with them.
        let again = Seek::Again {
            turned: false,
            times: 1,
        };
        assert_eq!(joined.seek(&again), Some(Found::At(None)));
        assert_eq!(stood(&joined).0, (1, 1));
        // `#` seeks back from the selection's start, wherever in it
        // the cursor is.
        joined.select(Span::Letters);
        joined.go(Motion::Right, 1);
        assert_eq!(joined.seek(&picked(true, 1)), Some(Found::At(None)));
        joined.unselect();
        assert_eq!(stood(&joined).0, (0, 0));
        // A whole line is sought as its text, here round to itself.
        joined.select(Span::Lines);
        assert_eq!(joined.seek(&picked(false, 1)), round);
        assert_eq!(stood(&joined).0, (0, 0));
        // Two lines are more than the screen's search can seek.
        joined.go(Motion::Down, 1);
        assert_eq!(joined.seek(&picked(false, 1)), Some(Found::Lines));
        joined.unselect();
        assert_eq!(stood(&joined).0, (0, 1));
        assert_eq!(joined.found(), None);
    }

    #[test]
    fn star_over_a_closed_fold_selected_seeks_nothing_since_the_fold_is_more_than_a_line() {
        let joined = on_the_first_run_closed();
        // The fold's row is its three lines, as what's copied is.
        joined.select(Span::Lines);
        let picked = Seek::Picked {
            back: false,
            times: 1,
        };
        assert_eq!(joined.seek(&picked), Some(Found::Lines));
        assert_eq!(read(&joined)[1], CLOSED, "the search opened the fold");
    }

    /// A key to a letter of the line: `f`, `F`, `t` or `T` and the
    /// letter after, or `;` where it's gone to `again`.
    fn to_letter(way: char, letter: char, again: bool) -> Motion {
        Motion::Letter(Letter {
            letter,
            back: way.is_uppercase(),
            till: way.eq_ignore_ascii_case(&'t'),
            again,
        })
    }

    #[test]
    fn a_key_to_a_letter_takes_the_cursor_along_its_line_and_a_selection_s_end_with_it() {
        let (joined, _, _) = shown("printf 'one two one\\na.b.c x'; sleep 30", "x");
        joined.stand(true);
        joined.go(Motion::Up, 1);
        joined.go(Motion::LineStart, 1);
        // A count is that many of the letter on, at once.
        joined.go(to_letter('f', 'o', false), 2);
        assert_eq!(stood(&joined).0, (8, 0));
        joined.go(to_letter('F', 'o', true), 1);
        assert_eq!(stood(&joined).0, (6, 0));
        // Fewer on the line than asked, and the cursor stays; the
        // line under it is no part of this one.
        joined.go(to_letter('f', 'o', false), 2);
        assert_eq!(stood(&joined).0, (6, 0));
        joined.go(to_letter('f', 'x', false), 1);
        assert_eq!(stood(&joined).0, (6, 0));
        // A selection's end goes with the cursor, as with any key
        // that moves it.
        joined.select(Span::Letters);
        joined.go(to_letter('t', 'e', false), 1);
        assert_eq!(stood(&joined).0, (9, 0));
        let (text, picked) = joined.yanked().expect("a selection to yank");
        assert_eq!((text.as_str(), picked), ("o on", Picked::Characters(4)));
    }

    #[test]
    fn a_key_to_a_letter_opens_a_closed_fold_the_cursor_is_on_as_the_others_along_a_line_do() {
        let joined = on_the_first_run_closed();
        assert_eq!(read(&joined)[1], CLOSED, "the run wasn't closed");
        joined.go(to_letter('f', 'x', false), 1);
        assert_ne!(read(&joined)[1], CLOSED, "the fold stayed closed");
    }

    #[test]
    fn percent_takes_the_cursor_to_a_bracket_s_other_end_and_a_selection_s_end_with_it() {
        let (joined, _, _) = shown("printf 'f(a,\\n  [b],\\n  c) x'; sleep 30", "x");
        joined.stand(true);
        joined.go(Motion::LineStart, 1);
        assert_eq!(stood(&joined).0, (0, 2));
        // The next bracket on the line is the one it goes from, to
        // its other end two lines up, and from that back again.
        joined.go(Motion::Match, 1);
        assert_eq!(stood(&joined).0, (1, 0));
        joined.go(Motion::Match, 1);
        assert_eq!(stood(&joined).0, (3, 2));
        // With none from the cursor on, it stays.
        joined.go(Motion::Right, 1);
        joined.go(Motion::Match, 1);
        assert_eq!(stood(&joined).0, (4, 2));
        // A selection's end goes with the cursor, as with any key
        // that moves it.
        joined.go(Motion::Up, 1);
        joined.select(Span::Letters);
        joined.go(Motion::Match, 1);
        assert_eq!(stood(&joined).0, (2, 1));
        let (text, picked) = joined.yanked().expect("a selection to yank");
        assert_eq!((text.as_str(), picked), ("[b]", Picked::Characters(3)));
    }

    #[test]
    fn percent_opens_a_closed_fold_its_bracket_s_other_end_is_in() {
        let script = "printf 'a (b\\n\\033[48;5;236m$ ran c) d\\033[m'; sleep 30";
        let (joined, _, _) = shown(script, "c) d");
        joined.stand(true);
        assert!(joined.fold(Fold::Close), "a box was no fold to close");
        assert_eq!(read(&joined)[1], "+-- 1 line: $ ran c) d");
        joined.go(Motion::Up, 1);
        joined.go(Motion::LineStart, 1);
        joined.go(Motion::Match, 1);
        assert_eq!(stood(&joined).0, (7, 1));
        assert_eq!(read(&joined)[1], "$ ran c) d", "the fold stayed closed");
    }

    #[test]
    fn a_count_before_percent_goes_that_far_down_the_lines_in_the_cursor_s_column() {
        // Sixty-one rows on a screen of twelve, shown from line 26.
        let script = "i=1; while [ $i -le 60 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; sleep 30";
        let (joined, _, _) = shown_in(script, "end", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 30);
        let after = |what: &str, column: u16, line: &str| {
            let ((stands, _), says) = stood(&joined);
            assert_eq!((stands, says.as_str()), (column, line), "after {what}");
        };
        after("thirty k", 3, "line 31");
        // That many hundredths of the lines, a part of one being one
        // more, as his editor counts them: of sixty-one, the seventh.
        joined.scroll(Move::Percent(10));
        after("10%", 3, "line 7");
        joined.scroll(Move::Percent(1));
        after("1%", 3, "line 1");
        // A line shorter than the column has the cursor on its last
        // letter, and past a hundred it goes nowhere.
        joined.scroll(Move::Percent(100));
        after("100%", 2, "end");
        joined.scroll(Move::Percent(50));
        after("50%", 3, "line 31");
        joined.scroll(Move::Percent(101));
        after("101%", 3, "line 31");
        // A selection's end goes with the cursor.
        joined.select(Span::Lines);
        joined.scroll(Move::Percent(49));
        after("49% selecting", 3, "line 30");
        assert_eq!(joined.picked(), Some(Picked::Lines(2)), "V then 49%");
    }

    #[test]
    fn a_search_being_typed_shows_its_match_and_gives_the_cursor_back_when_dropped() {
        let (joined, _, _) = shown("printf 'one two\\ntwo one\\none end'; sleep 30", "end");
        joined.stand(true);
        let from = stood(&joined).0;
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: true,
        };
        assert_eq!(joined.seek(&tries("t")), None);
        assert_eq!(stood(&joined).0, (0, 1), "it isn't on the match before");
        assert_eq!(joined.seek(&tries("tw")), None);
        assert_eq!(lit(&joined), (vec![(4, 0), (5, 0)], vec![(0, 1), (1, 1)]));
        assert_eq!(joined.seek(&Seek::Drops), None);
        assert_eq!(stood(&joined).0, from, "dropped, the cursor stayed");
        assert_eq!(lit(&joined), (vec![], vec![]));
        // Another cell's screen takes the search up as it was left.
        joined.seek(&Seek::Keeps {
            said: "two".to_owned(),
            back: true,
        });
        let (other, _, _) = shown("printf 'two'; sleep 30", "two");
        other.stand(true);
        other.seeks_as(&joined);
        assert_eq!(lit(&other).0.len() + lit(&other).1.len(), 3);
        let on = Seek::Again {
            turned: false,
            times: 1,
        };
        assert_eq!(other.seek(&on), Some(Found::At(None)));
        assert_eq!(stood(&other).0, (0, 0));
    }

    #[test]
    fn a_search_typed_while_the_cell_goes_on_begins_and_is_given_up_on_the_line_it_began_on() {
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!(was, ((3, 3), "line 29".into()));
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: false,
        };
        joined.seek(&tries(""));
        told_until(&joined, "more");
        // The next from line 29, on the rows that were shown: not the
        // next from the row it was on, among the cell's newest.
        joined.seek(&tries("line"));
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 2), "line 30".into()), 3)
        );
        told_until(&joined, "most");
        joined.seek(&Seek::Drops);
        assert_eq!((stood(&joined), joined.back()), (was, 8));
        // And kept, it's sought from there.
        joined.seek(&tries(""));
        told_until(&joined, "last");
        let kept = Seek::Keeps {
            said: "line".to_owned(),
            back: false,
        };
        assert_eq!(joined.seek(&kept), Some(Found::At(None)));
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 2), "line 30".into()), 8)
        );
    }

    #[test]
    fn a_search_typed_holds_what_s_shown_from_the_cell_s_last_line_too() {
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: false,
        };
        // Begun on the last line, where he'd follow the cell's newest.
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        let was = stood(&joined);
        assert_eq!(was, ((2, 5), "end".into()));
        joined.seek(&tries(""));
        told_until(&joined, "more");
        assert_eq!((stood(&joined), joined.back()), (was.clone(), 5));
        joined.seek(&Seek::Drops);
        assert_eq!((stood(&joined), joined.back()), (was, 5));
        // And with its match on the last line: a cursor that followed
        // from there would take where the search began with it.
        let (joined, _, _) = shown(TALKS, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        joined.seek(&tries("end"));
        assert_eq!(stood(&joined), ((0, 5), "end".into()));
        told_until(&joined, "more");
        assert_eq!((stood(&joined), joined.back()), (((0, 5), "end".into()), 5));
        joined.seek(&Seek::Drops);
        assert_eq!((stood(&joined), joined.back()), (was, 5));
    }

    #[test]
    fn a_search_typed_while_a_cell_draws_its_lines_again_is_given_up_where_it_began() {
        let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        assert_eq!(stood(&joined), ((3, 3), "line 29".into()));
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: false,
        };
        joined.seek(&tries("line 30"));
        assert_eq!(stood(&joined), ((0, 4), "line 30".into()));
        // A letter typed over the twenty lines the cell has drawn so
        // far goes where it goes among them.
        told_until(&joined, "again");
        joined.seek(&tries("line 3"));
        told_until(&joined, "grown");
        // Drawn again, the lines he was on are other lines here: as
        // far down the cell's talk as line 30 and line 29 were.
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 4), "line 10".into()), 30)
        );
        joined.seek(&Seek::Drops);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 3), "line 9".into()), 30)
        );
    }

    #[test]
    fn a_search_typed_over_a_screen_the_cell_gives_back_is_given_up_on_the_cell_s_newest() {
        // No count of lines on a full-screen program's screen finds
        // one on the cell's own.
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf 'end\\033[?1049h\\033[Hother'; read -r go; \
                      printf '\\033[?1049l'; sleep 30";
        let (joined, _, _) = shown(script, "other");
        joined.stand(true);
        joined.seek(&Seek::Tries {
            said: String::new(),
            back: false,
        });
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's own screen", |joined| {
            !joined.mode().contains(TermMode::ALT_SCREEN)
        });
        joined.seek(&Seek::Drops);
        assert_eq!((row(&joined, 5), joined.back()), ("end".into(), 0));
    }

    #[test]
    fn a_search_typed_in_a_window_made_wider_is_given_up_where_the_screen_wrapped_it_to() {
        // Half as many lines have scrolled off, and the cell wrote
        // none of them.
        let script = "i=1; while [ $i -le 30 ]; do \
                      echo line $i is as long as a row and half of another, to wrap; \
                      i=$((i+1)); done; printf end; sleep 30";
        let (mut joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 40);
        assert_eq!(joined.back(), 37, "the view isn't back");
        // Found on the cell's newest, thirty-seven rows of the old
        // width from where the view began.
        joined.seek(&Seek::Tries {
            said: "end".to_owned(),
            back: false,
        });
        assert_eq!(joined.back(), 0, "the view isn't on the match");
        joined.resize(Size {
            columns: 80,
            ..SIZE
        });
        joined.keep(Instant::now());
        assert_eq!((stood(&joined), joined.back()), (((0, 5), "end".into()), 0));
        // Only the column is where it began: a line's squares are
        // the same ones however it wraps.
        joined.seek(&Seek::Drops);
        assert_eq!((stood(&joined), joined.back()), (((3, 5), "end".into()), 0));
    }

    #[test]
    fn a_search_given_up_while_a_cell_still_owes_its_lines_ends_where_it_began() {
        // Given up before the cell clears its lines, and while it has
        // drawn only some of them again: the same lines both times.
        let gives_up = |up: u32, owed: bool| {
            let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
            joined.stand(true);
            joined.go(Motion::Up, up);
            joined.seek(&Seek::Tries {
                said: "end".to_owned(),
                back: false,
            });
            assert_eq!((stood(&joined), joined.back()), (((0, 5), "end".into()), 0));
            if !owed {
                joined.seek(&Seek::Drops);
            }
            told_until(&joined, "again");
            if owed {
                joined.seek(&Seek::Drops);
            }
            told_until(&joined, "grown");
            (stood(&joined), joined.back())
        };
        // The forty lines the cell goes on with hold rows that read
        // as his did, nearer than the hundred he's looked for within:
        // he's on those, counted onto a line 3 before them.
        let began = gives_up(8, false);
        assert_eq!(began, (((3, 2), "line 23".into()), 15));
        assert_eq!(gives_up(8, true), began);
        // Begun with the cell's newest shown, and found on its last
        // line: he isn't taken for following it from there.
        let began = gives_up(2, false);
        assert_eq!(began, (((3, 3), "line 29".into()), 10));
        assert_eq!(gives_up(2, true), began);
    }

    #[test]
    fn a_search_kept_while_a_cell_still_owes_its_lines_is_left_where_the_count_puts_him() {
        // The rows kept read where the search began, two lines over
        // the match he's put back on: looked for from there, they'd
        // take him off it to rows that read as those did.
        let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let sought = Seek::Tries {
            said: "line 25".to_owned(),
            back: false,
        };
        joined.seek(&sought);
        assert_eq!(stood(&joined).1, "line 25");
        told_until(&joined, "again");
        joined.seek(&Seek::Keeps {
            said: "line 25".to_owned(),
            back: false,
        });
        told_until(&joined, "grown");
        assert_eq!(stood(&joined).1, "line 5");
    }

    #[test]
    fn a_search_typed_over_a_cell_begun_anew_is_given_up_on_the_cell_s_newest() {
        // Three lines back in a talk he never read is nowhere he was.
        let (joined, _, _) = shown(&format!("{REDRAWS} 20"), "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        assert_eq!(joined.back(), 5, "the view isn't back");
        joined.seek(&Seek::Tries {
            said: "end".to_owned(),
            back: false,
        });
        told_until(&joined, "again");
        let cleared = Instant::now();
        joined.keep(cleared);
        joined.keep(cleared + REDRAWN);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 0), "line 16".into()), 0)
        );
        joined.seek(&Seek::Drops);
        assert_eq!(
            (stood(&joined), joined.back()),
            (((3, 0), "line 16".into()), 0)
        );
    }

    #[test]
    fn past_what_the_screen_keeps_a_search_typed_on_the_newest_begins_on_its_line() {
        let script = "stty -echo; i=1; while [ $i -le 10010 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; echo; echo more; printf last; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 2);
        let was = stood(&joined);
        assert_eq!((&was, joined.back()), (&((3, 3), "line 10009".into()), 0));
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: false,
        };
        joined.seek(&tries(""));
        told_until(&joined, "last");
        // Two lines under it now, the match isn't left on the last
        // row: the view comes to the newest, where it began.
        joined.seek(&tries("end"));
        assert_eq!((stood(&joined), joined.back()), (((0, 3), "end".into()), 0));
        joined.seek(&Seek::Drops);
        assert_eq!((stood(&joined), joined.back()), (was, 2));
    }

    #[test]
    fn past_what_the_screen_keeps_a_search_typed_on_the_last_line_holds_what_s_shown() {
        let script = "stty -echo; i=1; while [ $i -le 10010 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; echo; echo more; printf last; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Left, 1);
        let was = stood(&joined);
        assert_eq!((&was, joined.back()), (&((2, 5), "end".into()), 0));
        joined.seek(&Seek::Tries {
            said: String::new(),
            back: false,
        });
        told_until(&joined, "last");
        assert_eq!((stood(&joined), joined.back()), (was, 2));
    }

    #[test]
    fn past_what_the_screen_keeps_a_search_typed_on_a_view_that_s_back_begins_on_its_line() {
        // The screen holds such a view on its lines itself, and says
        // of no line more that it has scrolled off.
        let script = "stty -echo; i=1; while [ $i -le 10010 ]; do echo line $i; i=$((i+1)); done; \
                      printf end; read -r go; echo; echo more; printf last; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let was = stood(&joined);
        assert_eq!((&was, joined.back()), (&((3, 2), "line 10003".into()), 5));
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: false,
        };
        joined.seek(&tries(""));
        told_until(&joined, "last");
        joined.seek(&tries("line 10004"));
        assert_eq!(
            (stood(&joined), joined.back()),
            (((0, 2), "line 10004".into()), 6)
        );
        joined.seek(&Seek::Drops);
        assert_eq!((stood(&joined), joined.back()), (was, 7));
    }

    /// The squares given the selection's ground.
    fn selected(joined: &Joined) -> Squares {
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        joined.draw(&mut frame);
        joined.light(&mut frame, &lights());
        let squares = (0..SIZE.rows).flat_map(|row| (0..SIZE.columns).map(move |col| (col, row)));
        squares
            .filter(|(column, row)| frame.get(*column, *row).style.ground == Color::DarkBlue)
            .collect()
    }

    #[test]
    fn the_cursor_keeps_to_a_line_s_letters_as_vim_s_and_a_copy_leaves_it_at_the_start() {
        let script = "printf 'one two\\n\\nthree four\\nfive'; sleep 30";
        let (joined, _, _) = shown(script, "five");
        joined.stand(true);
        // It starts where the cell's own rests, a square past "five".
        assert_eq!(stood(&joined).0, (4, 3));
        // A line with nothing on it holds it on its first square, and
        // the next gives it back the column it went up in.
        for wanted in [(4, 2), (0, 1), (4, 0)] {
            joined.go(Motion::Up, 1);
            assert_eq!(stood(&joined).0, wanted, "k went elsewhere");
        }
        // l stops on a line's last letter, and from a line's end j
        // and k keep to each line's end, as Vim's do after `$`.
        joined.go(Motion::LineEnd, 1);
        joined.go(Motion::Right, 3);
        assert_eq!(stood(&joined).0, (6, 0), "l went past the line's end");
        joined.go(Motion::Down, 3);
        assert_eq!(stood(&joined).0, (3, 3), "j kept a column the line hasn't");
        // A line put elsewhere in the view leaves that end wanted.
        joined.scroll(Move::Put(Put::Middle));
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).0, (9, 2), "z z forgot the end k wants");
        joined.go(Motion::Down, 1);
        // A copy by lines leaves it on the first of them.
        joined.select(Span::Lines);
        joined.go(Motion::Up, 2);
        let lines = ("\nthree four\nfive\n".to_owned(), Picked::Lines(3));
        assert_eq!(joined.yanked(), Some(lines));
        assert_eq!(stood(&joined).0, (0, 1));
        assert!(joined.selects(), "what was copied is held no more");
        // And one by letters on the first of those.
        joined.unselect();
        joined.go(Motion::Down, 1);
        joined.select(Span::Letters);
        joined.go(Motion::WordEnd, 1);
        let letters = ("three".to_owned(), Picked::Characters(5));
        assert_eq!(joined.yanked(), Some(letters));
        assert_eq!(stood(&joined).0, (0, 2));
    }

    #[test]
    fn y_from_normal_copies_lines_or_an_object_with_nothing_selected_and_goes_to_its_start() {
        let script = "printf 'one (two three)\\nfour\\n\\nfive six'; sleep 30";
        let (joined, _, _) = shown(script, "six");
        let object = |around, of| Taken::Of(Object { around, of });
        let copied = |text: &str, picked| Some((text.to_owned(), picked));
        // The cursor is his once y has taken it somewhere, as after
        // a key that moved it: it's the cell's to place no more.
        joined.stand(true);
        let last = copied("five six\n", Picked::Lines(1));
        assert_eq!(joined.operated(object(false, Of::Paragraph), 1), last);
        joined.stand(true);
        assert_eq!(
            stood(&joined).0,
            (0, 3),
            "the cursor went back to the cell's"
        );
        joined.go(Motion::Up, 3);
        joined.go(Motion::WordOn, 2);
        joined.go(Motion::Right, 1);
        assert_eq!(stood(&joined).0, (6, 0));
        // The word under the cursor, which goes to its first letter;
        // it's held as a selection is, for the window to leave lit.
        let word = object(false, Of::Word(Word::Small));
        assert_eq!(
            joined.operated(word, 1),
            copied("two", Picked::Characters(3))
        );
        assert_eq!(stood(&joined).0, (5, 0));
        assert!(joined.selects(), "what was copied isn't held");
        let round = object(true, Of::Block('(', ')'));
        let block = copied("(two three)", Picked::Characters(11));
        assert_eq!(joined.operated(round, 1), block);
        assert_eq!(stood(&joined).0, (4, 0));
        // Lines leave the cursor where it is, and a paragraph takes
        // it to its first line's first square.
        let lines = copied("one (two three)\nfour\n", Picked::Lines(2));
        assert_eq!(joined.operated(Taken::Lines, 2), lines);
        assert_eq!(stood(&joined).0, (4, 0));
        assert_eq!(joined.operated(object(false, Of::Paragraph), 1), lines);
        assert_eq!(stood(&joined).0, (0, 0));
        // Words counted past their line's end take the end with
        // them, as his editor's operator does, which no selection's
        // squares say: from the i of six, with no line under it.
        joined.go(Motion::Down, 3);
        joined.go(Motion::WordOn, 1);
        joined.go(Motion::Right, 1);
        let (text, _) = joined.operated(word, 2).expect("two words to copy");
        assert_eq!(text, "six\n");
        assert_eq!(stood(&joined).0, (5, 3));
        // And from a line's first letter they're whole lines.
        joined.go(Motion::Up, 2);
        joined.go(Motion::LineStart, 1);
        let whole = copied("four\n\n", Picked::Lines(2));
        assert_eq!(joined.operated(word, 2), whole);
        // Where the screen holds none of it, nothing is copied or
        // held, and the cursor stays.
        joined.go(Motion::WordEnd, 1);
        assert_eq!(joined.operated(object(false, Of::Quote('"')), 1), None);
        assert_eq!(stood(&joined).0, (3, 1));
        assert!(
            !joined.selects(),
            "something is held where nothing was copied"
        );
    }

    /// What the screen's selection would copy, the cursor left be.
    fn copies(joined: &Joined) -> Option<String> {
        joined.screen.lock().selection_to_string()
    }

    #[test]
    fn a_selection_follows_the_cursor_and_lights_each_row_to_its_line_s_end() {
        let script = "printf 'one two\\n\\nthree \\033[4mfour\\033[0m\\nfive'; sleep 30";
        let (joined, _, _) = shown(script, "five");
        joined.stand(true);
        assert_eq!((joined.picked(), joined.selects()), (None, false));
        assert_eq!(joined.yanked(), None);
        joined.go(Motion::Up, 3);
        joined.go(Motion::LineStart, 1);
        joined.select(Span::Letters);
        assert_eq!(joined.picked(), Some(Picked::Characters(1)));
        assert_eq!(selected(&joined), [(0, 0)]);
        joined.go(Motion::WordEnd, 1);
        assert_eq!(joined.picked(), Some(Picked::Characters(3)));
        assert_eq!(copies(&joined).as_deref(), Some("one"));
        assert_eq!(selected(&joined), [(0, 0), (1, 0), (2, 0)]);
        // Onto the third row: the first is lit a square past its last
        // letter, an empty one in its one square, and no further.
        joined.go(Motion::Down, 2);
        assert_eq!(joined.picked(), Some(Picked::Lines(3)));
        assert_eq!(copies(&joined).as_deref(), Some("one two\n\nthr"));
        let lit = selected(&joined);
        let on = |row: u16| lit.iter().filter(|square| square.1 == row).count();
        assert_eq!((on(0), on(1), on(2), lit.len()), (8, 1, 3, 12), "{lit:?}");
        // By lines each row is its whole line, and a square selected
        // keeps the line the cell drew under it.
        joined.select(Span::Lines);
        assert_eq!(joined.picked(), Some(Picked::Lines(3)));
        assert_eq!(copies(&joined).as_deref(), Some("one two\n\nthree four\n"));
        assert_eq!(selected(&joined).len(), 8 + 1 + 11);
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        joined.draw(&mut frame);
        joined.light(&mut frame, &lights());
        assert_eq!(frame.get(7, 2).style.under, Under::Single);
        // A search takes its end to what's found, lit over it.
        let kept = Seek::Keeps {
            said: "five".to_owned(),
            back: false,
        };
        assert_eq!(joined.seek(&kept), Some(Found::At(None)));
        assert_eq!(joined.picked(), Some(Picked::Lines(4)));
        assert_eq!(selected(&joined).len(), 8 + 1 + 11 + 1);
        // A key that scrolls takes the cursor, and so the end, with it.
        joined.scroll(Move::Top);
        assert_eq!(joined.picked(), Some(Picked::Lines(1)), "g g left its end");
        // Put out, nothing is held; and the keys given back to the
        // cell take one with them.
        joined.unselect();
        assert_eq!((joined.picked(), selected(&joined)), (None, vec![]));
        joined.select(Span::Letters);
        joined.stand(false);
        assert_eq!(joined.picked(), None, "it outlived the cursor it's made by");
    }

    #[test]
    fn a_selection_follows_the_cursor_from_part_to_part() {
        // Three parts, a row each but the last: an answer, a box and
        // an answer of two rows.
        let script = "printf 'one\\n\\033[48;5;236m $ ls \\033[m\\ntwo\\nthree'; sleep 30";
        let (joined, _, _) = shown(script, "three");
        joined.stand(true);
        joined.scroll(Move::Top);
        joined.select(Span::Lines);
        joined.part(false, 2);
        assert_eq!(joined.picked(), Some(Picked::Lines(3)), "]] left its end");
        joined.part(true, 1);
        assert_eq!(joined.picked(), Some(Picked::Lines(2)), "[[ left its end");
    }

    #[test]
    fn a_selection_goes_when_the_cell_draws_over_what_was_selected() {
        let script = "printf 'one two\\nthree'; read -r go; printf '\\033[2J\\033[Hnew'; sleep 30";
        let (joined, _, _) = shown(script, "three");
        joined.stand(true);
        joined.select(Span::Lines);
        assert_eq!(joined.picked(), Some(Picked::Lines(1)));
        joined.write(b"\n".to_vec());
        let started = Timed::start();
        while joined.picked().is_some() {
            assert!(
                started.within(PATIENCE),
                "the screen cleared and the selection stayed: it {}",
                started.said(PATIENCE)
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!((joined.selects(), selected(&joined)), (false, vec![]));
    }

    /// What a shell prints of an answer, two boxes a blank row apart,
    /// an answer and a box.
    const BOXED: &str = "one\\n\\033[48;5;236m$ ran this\\033[m\\n\\n\
                         \\033[48;5;236mand this\\033[m\\ntwo\\n\
                         \\033[48;5;236m$ last\\033[m";

    /// A cell that draws those, joined with the keys the window's and
    /// its cursor on the first box.
    pub(super) fn on_the_first_box() -> Joined {
        let (joined, _, _) = shown(&format!("printf '{BOXED}'; sleep 30"), "$ last");
        joined.stand(true);
        joined.scroll(Move::Top);
        joined.go(Motion::LineStart, 1);
        joined.go(Motion::Down, 1);
        joined
    }

    /// What each row of the cell's screen reads now.
    pub(super) fn read(joined: &Joined) -> Vec<String> {
        (0..SIZE.rows).map(|at| row(joined, at)).collect()
    }

    /// What the first run of boxes reads closed, as Vim says a closed
    /// fold, and each of its two boxes closed within it.
    pub(super) const CLOSED: &str = "+-- 3 lines: $ ran this";
    const FIRST: &str = "+--- 1 line: $ ran this";
    const SECOND: &str = "+--- 1 line: and this";

    /// That cell with the run its cursor is in closed: the box it's
    /// on first, and from that box's closed row the run.
    fn on_the_first_run_closed() -> Joined {
        let joined = on_the_first_box();
        assert!(joined.fold(Fold::Close), "a box was no fold to close");
        assert_eq!(
            read(&joined)[1..4],
            [FIRST, "", "and this"],
            "the box alone"
        );
        assert!(joined.fold(Fold::Close), "a closed box's run was no fold");
        joined
    }

    /// What the last box reads closed.
    pub(super) const LAST: &str = "+-- 1 line: $ last";

    /// A cell that runs a script drawing those boxes, joined once it
    /// has drawn a word with the keys the window's and every fold
    /// closed.
    fn every_fold_closed(script: &str, drawn: &str) -> Joined {
        let (joined, _, _) = shown(script, drawn);
        joined.stand(true);
        assert!(joined.fold(Fold::CloseAll), "every fold wasn't closed");
        joined
    }

    #[test]
    fn a_closed_fold_is_one_row_in_place_which_j_and_k_go_over_as_one_line() {
        let joined = on_the_first_run_closed();
        assert_eq!(read(&joined), ["one", CLOSED, "two", "$ last", "", ""]);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()));
        // Its row is said in the fold's own style, edge to edge.
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        joined.draw(&mut frame);
        joined.light(&mut frame, &lights());
        let styled = |row: u16| (frame.get(0, row).style, frame.get(39, row).style);
        assert_eq!(styled(1), (lights().folded, lights().folded));
        assert_ne!(styled(2).0, lights().folded, "an answer is said as a fold");
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined), ((0, 2), "two".into()));
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()));
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined), ((0, 0), "one".into()));
        joined.go(Motion::Down, 3);
        assert_eq!(stood(&joined), ((0, 3), "$ last".into()));
        // The cell is shown its screen as it drew it while the keys
        // are its own, and the fold again once they're the window's.
        joined.stand(false);
        assert_eq!(read(&joined)[1..4], ["$ ran this", "", "and this"]);
        joined.stand(true);
        assert_eq!(read(&joined)[1..3], [CLOSED, "two"]);
    }

    #[test]
    fn a_selection_on_a_closed_fold_holds_the_fold_whole_and_copies_all_of_it() {
        let joined = on_the_first_run_closed();
        // By lines on the fold's row alone it holds the fold's three,
        // and its row is lit from edge to edge.
        joined.select(Span::Lines);
        assert_eq!(joined.picked(), Some(Picked::Lines(3)), "V on the fold");
        let lit = selected(&joined);
        let across = usize::from(SIZE.columns);
        let on = |lit: &Squares, row: u16| lit.iter().filter(|square| square.1 == row).count();
        assert_eq!(
            (on(&lit, 1), lit.len()),
            (across, across),
            "the fold's row alone"
        );
        // Its ends are still his: down a line it holds the answer
        // under the fold too, and up past where it began the line
        // over it, the fold whole either way.
        joined.go(Motion::Down, 1);
        assert_eq!(joined.picked(), Some(Picked::Lines(4)), "down a line");
        joined.go(Motion::Up, 2);
        assert_eq!(joined.picked(), Some(Picked::Lines(4)), "up a line");
        let (text, picked) = joined.yanked().expect("a selection to yank");
        assert_eq!(picked, Picked::Lines(4), "the yank's own count");
        assert_eq!(text, "one\n$ ran this\n\nand this\n", "what V copied");
        assert_eq!(read(&joined)[1], CLOSED, "the copy opened the fold");
        // Begun under the fold and taken up over it, it holds from
        // where it began: reading it with the fold whole left his
        // own ends be.
        joined.unselect();
        joined.go(Motion::Down, 2);
        joined.select(Span::Lines);
        joined.go(Motion::Up, 1);
        assert_eq!(joined.picked(), Some(Picked::Lines(4)), "up onto the fold");
        joined.go(Motion::Up, 1);
        assert_eq!(joined.picked(), Some(Picked::Lines(5)), "up over the fold");
        let lit = selected(&joined);
        assert_eq!(on(&lit, 1), across, "a fold between a selection's ends");
        // By letters from the line over it, it ends at the end of
        // the fold's last line, past its last letter, and so takes
        // that line's end too, as Vim's does.
        joined.unselect();
        joined.select(Span::Letters);
        joined.go(Motion::Down, 1);
        assert_eq!(joined.picked(), Some(Picked::Lines(4)), "v onto the fold");
        assert_eq!(on(&selected(&joined), 1), across, "the fold's row under v");
        let (text, _) = joined.yanked().expect("a selection to yank");
        assert_eq!(text, "one\n$ ran this\n\nand this\n", "what v copied");
        // Open, a selection holds the lines it's on and no more.
        joined.unselect();
        assert!(joined.fold(Fold::OpenAll), "the folds weren't opened");
        joined.go(Motion::Down, 1);
        joined.select(Span::Lines);
        assert_eq!(
            joined.picked(),
            Some(Picked::Lines(1)),
            "with the fold open"
        );
    }

    #[test]
    fn a_closed_fold_is_held_whole_with_lines_scrolled_off_over_it() {
        // Six lines are under the boxes and the screen shows six, so
        // the boxes are on lines the screen counts back from its own.
        let script = format!("printf '{BOXED}\\np\\nq\\nr\\ns\\nt\\nu'; sleep 30");
        let joined = every_fold_closed(&script, "u");
        joined.scroll(Move::Top);
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()), "where it began");
        joined.select(Span::Lines);
        assert_eq!(joined.picked(), Some(Picked::Lines(3)), "V on the fold");
        let across = usize::from(SIZE.columns);
        assert_eq!(selected(&joined).len(), across, "the fold's row alone");
        // Down two rows is the last box, a fold of one line.
        joined.go(Motion::Down, 2);
        assert_eq!(joined.picked(), Some(Picked::Lines(5)), "to the last box");
        let (text, _) = joined.yanked().expect("a selection to yank");
        assert_eq!(
            text, "$ ran this\n\nand this\ntwo\n$ last\n",
            "what V copied"
        );
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()), "where y left it");
    }

    #[test]
    fn a_box_closes_within_its_run_which_closes_from_the_box_s_row_and_opens_onto_it() {
        let joined = on_the_first_box();
        let boxed = ["one", "$ ran this", "", SECOND, "two", "$ last"];
        // On the second box, closing closes it alone, and j and k
        // go over it as one line.
        joined.go(Motion::Down, 2);
        assert!(joined.fold(Fold::Close), "a box was no fold to close");
        assert_eq!(read(&joined), boxed, "the second box alone");
        assert_eq!(stood(&joined), ((0, 3), SECOND.into()), "on the closed box");
        joined.go(Motion::Down, 1);
        assert_eq!(stood(&joined), ((0, 4), "two".into()), "down from it");
        joined.go(Motion::Up, 3);
        assert_eq!(stood(&joined), ((0, 1), "$ ran this".into()), "up over it");
        joined.go(Motion::Down, 2);
        // A selection on it holds its one line.
        joined.select(Span::Lines);
        assert_eq!(joined.picked(), Some(Picked::Lines(1)), "V on the box");
        joined.unselect();
        // From its closed row the run closes, and opens with the
        // box in it closed still and the cursor on that box, where
        // its line is.
        assert!(joined.fold(Fold::Close), "a closed box's run was no fold");
        assert_eq!(read(&joined), ["one", CLOSED, "two", "$ last", "", ""]);
        assert_eq!(stood(&joined), ((0, 1), CLOSED.into()), "on the closed run");
        assert!(joined.fold(Fold::Open), "a closed run was no fold to open");
        assert_eq!(read(&joined), boxed, "the run opened onto its boxes");
        assert_eq!(stood(&joined), ((0, 3), SECOND.into()), "on his box still");
        // And the box opens by itself from there.
        let open = ["one", "$ ran this", "", "and this", "two", "$ last"];
        assert!(joined.fold(Fold::Open), "a closed box was no fold to open");
        assert_eq!(read(&joined), open, "the box opened");
        assert_eq!(stood(&joined), ((0, 3), "and this".into()), "in the box");
        // Closed twice and turned about twice is as it began, as
        // Vim leaves nested folds.
        for fold in [Fold::Close, Fold::Close, Fold::Toggle, Fold::Toggle] {
            assert!(joined.fold(fold), "{fold:?} found no fold on a box");
        }
        assert_eq!(read(&joined), open, "closed twice, turned about twice");
        assert_eq!(stood(&joined), ((0, 3), "and this".into()), "where he was");
    }

    #[test]
    fn a_paragraph_key_goes_over_the_closed_fold_it_s_on_and_opens_one_it_ends_in() {
        let joined = on_the_first_run_closed();
        // The run holds a line with nothing on it, which is no stop
        // while the run is closed and the cursor on it: Vim's } goes
        // over a closed fold whole. Nothing under it is empty, so it
        // ends on the last line's last letter.
        joined.go(Motion::ParagraphOn, 1);
        assert_eq!(read(&joined), ["one", CLOSED, "two", "$ last", "", ""]);
        assert_eq!(stood(&joined), ((5, 3), "$ last".into()));
        // And { from on it goes over it to the first line.
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).1, "two");
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).1, CLOSED);
        joined.go(Motion::ParagraphBack, 1);
        assert_eq!(stood(&joined), ((0, 0), "one".into()));
        assert_eq!(read(&joined)[1], CLOSED, "gone over, the fold opened");
        // From under it, the line that holds nothing is in the fold:
        // the cursor goes there and the fold opens, as Vim's does.
        joined.go(Motion::Down, 2);
        assert_eq!(stood(&joined).1, "two");
        joined.go(Motion::ParagraphBack, 1);
        assert_eq!(stood(&joined), ((0, 2), String::new()));
        assert_eq!(
            read(&joined)[4..],
            ["two", "$ last"],
            "the fold stayed closed"
        );
    }

    #[test]
    fn a_fold_opens_by_its_key_and_where_the_cursor_goes_into_it() {
        let joined = on_the_first_box();
        let open = ["one", "$ ran this", "", "and this", "two", "$ last"];
        let shut = ["one", CLOSED, "two", "+-- 1 line: $ last", "", ""];
        assert!(joined.fold(Fold::CloseAll), "every fold wasn't closed");
        assert_eq!(read(&joined), shut);
        assert!(joined.fold(Fold::OpenAll), "every fold wasn't opened");
        assert_eq!(read(&joined), open);
        // Turned about it closes, and opens again.
        assert!(joined.fold(Fold::Toggle), "a box was no fold to turn about");
        assert_eq!(
            read(&joined)[1..4],
            [FIRST, "", "and this"],
            "the box alone"
        );
        assert!(
            joined.fold(Fold::Toggle),
            "a closed fold was none to turn about"
        );
        assert_eq!(read(&joined), open);
        // A closed run turned about opens onto its boxes, and again
        // opens the box the cursor is in.
        joined.fold(Fold::CloseAll);
        assert!(joined.fold(Fold::Toggle), "a closed run was none to turn");
        let each = ["one", FIRST, "", SECOND, "two", LAST];
        assert_eq!(read(&joined), each, "the run turned about");
        assert!(joined.fold(Fold::Toggle), "a closed box was none to turn");
        assert_eq!(read(&joined)[1..4], ["$ ran this", "", SECOND], "its box");
        // Along its line the cursor goes into the fold, which opens:
        // the run and the box it's in, the box beside it closed still.
        joined.fold(Fold::CloseAll);
        joined.go(Motion::Right, 1);
        assert_eq!(read(&joined)[..4], ["one", "$ ran this", "", SECOND]);
        assert_eq!(
            read(&joined)[5],
            "+-- 1 line: $ last",
            "the other fold opened"
        );
        // Come onto from under, a closed run is gone into from its
        // first line all the same, where Vim's cursor is on one.
        joined.fold(Fold::CloseAll);
        joined.go(Motion::Down, 1);
        joined.go(Motion::Up, 1);
        joined.go(Motion::Right, 1);
        assert_eq!(read(&joined)[..4], ["one", "$ ran this", "", SECOND]);
        let first = ((2, 1), "$ ran this".into());
        assert_eq!(stood(&joined), first, "gone into from under");
        // So does what a search finds in one.
        joined.fold(Fold::CloseAll);
        joined.go(Motion::Up, 1);
        let sought = Seek::Keeps {
            said: "and".to_owned(),
            back: false,
        };
        assert_eq!(joined.seek(&sought), Some(Found::At(None)));
        assert_eq!(stood(&joined), ((0, 3), "and this".into()));
        // What the cell answered is no fold.
        joined.go(Motion::Down, 1);
        for fold in [Fold::Close, Fold::Open, Fold::Toggle] {
            assert!(!joined.fold(fold), "{fold:?} found a fold in an answer");
        }
        // A word on from the answer is in the last fold, which opens.
        joined.fold(Fold::CloseAll);
        joined.go(Motion::WordOn, 1);
        assert_eq!(stood(&joined), ((0, 3), "$ last".into()));
        // That box is by itself: one fold, which turns about whole.
        assert!(joined.fold(Fold::Toggle), "a box by itself was no fold");
        assert_eq!(read(&joined)[3], LAST, "a box by itself closed");
        assert!(joined.fold(Fold::Toggle), "a box by itself was no fold");
        assert_eq!(read(&joined)[3], "$ last", "a box by itself opened");
    }

    #[test]
    fn folds_are_closed_gone_over_and_lit_under_with_lines_scrolled_off_the_screen() {
        // Four lines are over the six the screen shows, and two of
        // those fill the rows the closed folds leave.
        let script = format!("printf 'a\\nb\\nc\\nd\\n{BOXED}'; sleep 30");
        let joined = every_fold_closed(&script, "$ last");
        let last = LAST;
        let newest = ["c", "d", "one", CLOSED, "two", last];
        assert_eq!(read(&joined), newest, "on the newest");
        // He's in the last fold: up is the answer, then the fold over
        // it, then the answer over that.
        let mut up = Vec::new();
        for _ in 0..3 {
            joined.go(Motion::Up, 1);
            up.push(stood(&joined).1);
        }
        assert_eq!(up, ["two", CLOSED, "one"]);
        // Which is the row its margin is kept by, with the fold one
        // row under it: by the screen's own lines it's on the edge.
        assert_eq!(joined.back(), 0, "the view went after him");
        let sought = Seek::Keeps {
            said: "two".to_owned(),
            back: false,
        };
        assert_eq!(joined.seek(&sought), Some(Found::At(None)));
        joined.scroll(Move::Top);
        let oldest = ["a", "b", "c", "d", "one", CLOSED];
        assert_eq!(read(&joined), oldest, "from the oldest");
        // A line on, the fold's row has a line under it that the
        // screen's own view ends over, and what the search found on
        // it is lit there.
        joined.scroll(Move::Lines(-1));
        let on = ["b", "c", "d", "one", CLOSED, "two"];
        assert_eq!(read(&joined), on, "a line on");
        let found = [(0, 5), (1, 5), (2, 5)];
        assert_eq!(lit(&joined).0, found, "a match drawn up isn't lit");
        // And a line more is the newest, where the screen stays.
        joined.scroll(Move::Lines(-1));
        assert_eq!(read(&joined), newest, "two lines on");
        assert_eq!(joined.back(), 0, "the screen isn't on its newest");
    }

    #[test]
    fn the_view_keeps_its_margin_by_rows_after_a_jump_to_a_line_under_a_closed_fold() {
        type Jump<'a> = &'a dyn Fn(&Joined);
        // Six lines are under the boxes, and the screen shows six.
        let script = format!("printf '{BOXED}\\np\\nq\\nr\\ns\\nt\\nu'; sleep 30");
        let joined = every_fold_closed(&script, "u");
        // By the screen's own lines the answer under the first fold
        // is past the middle of a view from the oldest, which would
        // go a line on after it: by its rows it's the third, and the
        // view stays.
        let oldest = ["one", CLOSED, "two", LAST, "p", "q"];
        let sought = Seek::Keeps {
            said: "two".to_owned(),
            back: false,
        };
        let jumps: [(&str, Jump); 4] = [
            ("a search", &|joined| drop(joined.seek(&sought))),
            ("]]", &|joined| joined.part(false, 2)),
            ("the outline's row", &|joined| joined.goes_to(4)),
            ("a yank", &|joined| {
                joined.go(Motion::Down, 2);
                joined.select(Span::Lines);
                joined.go(Motion::Down, 4);
                assert_eq!(row(joined, 0), "p", "going down left the view");
                assert!(joined.yanked().is_some(), "nothing was copied");
            }),
        ];
        for (what, jump) in jumps {
            joined.scroll(Move::Top);
            jump(&joined);
            let rows = (read(&joined), stood(&joined));
            let wanted = (oldest.map(String::from).to_vec(), ((0, 2), "two".into()));
            assert_eq!(rows, wanted, "after {what}");
        }
        // The last box is on a row shown already, the last line of
        // the screen's own view: a jump to it opens it at a search,
        // and leaves the view as it was before the search was typed,
        // which moved it as it found the word.
        let said = || "last".to_owned();
        let typed = Seek::Tries {
            said: said(),
            back: false,
        };
        let under = Seek::Keeps {
            said: said(),
            back: false,
        };
        let near: [(&str, Jump); 3] = [
            ("a search", &|joined| {
                joined.seek(&typed);
                joined.seek(&under);
            }),
            ("]]", &|joined| joined.part(false, 3)),
            ("the outline's row", &|joined| joined.goes_to(5)),
        ];
        let opened = ["one", CLOSED, "two", "$ last", "p", "q"].map(String::from);
        for (what, jump) in near {
            joined.scroll(Move::Top);
            jump(&joined);
            let rows = (read(&joined), stood(&joined).1);
            assert_eq!(
                rows,
                (opened.to_vec(), "$ last".into()),
                "to a row shown, {what}"
            );
        }
        // While the keys are the cell's no fold is shown, and the
        // view is moved by the screen's own lines.
        joined.scroll(Move::Bottom);
        joined.stand(false);
        joined.scroll(Move::Lines(3));
        let bare = ["and this", "two", "$ last", "p", "q", "r"];
        assert_eq!(read(&joined), bare, "with the keys the cell's");
    }

    #[test]
    fn a_window_on_the_newest_with_folds_closed_goes_on_with_the_cell_only_as_he_follows_it() {
        // The cell's own cursor is a line over its last, as a
        // session's is over its status line, and no key has moved
        // the window's: the cell is followed.
        let script = format!(
            "stty -echo; printf 'a\\nb\\nc\\nd\\n{BOXED}\\n\\033[A'; read -r go; \
             printf '\\n\\nmore'; sleep 30"
        );
        let joined = every_fold_closed(&script, "$ last");
        told_until(&joined, "more");
        let followed = ["one", CLOSED, "two", LAST, "", "more"];
        assert_eq!(read(&joined), followed, "with the cursor the cell's");
        // A selection is of lines being read, and stays on them from
        // the last line too: the view goes on only the line that the
        // margin under his cursor asks.
        let script = format!(
            "stty -echo; printf 'a\\nb\\nc\\nd\\n{BOXED}'; read -r go; printf '\\nmore'; sleep 30"
        );
        let joined = every_fold_closed(&script, "$ last");
        joined.go(Motion::Down, 1);
        joined.select(Span::Lines);
        let held = read(&joined);
        assert_eq!(held[0], "c", "the rows the folds left weren't filled");
        told_until(&joined, "more");
        joined.keep(Instant::now());
        let on = ["d", "one", CLOSED, "two", LAST, "more"];
        assert_eq!(read(&joined), on, "with a selection");
        assert_eq!(stood(&joined).1, LAST, "the selection's end left its line");
        // A fold key that closes nothing more leaves him on the last
        // line of a closed fold of two, and following from it.
        let script = "stty -echo; printf 'a\\nb\\nc\\nd\\ne\\n\\033[48;5;236m$ x\\033[m\\n\
                      \\033[48;5;236m$ y\\033[m'; read -r go; printf '\\nm\\nn\\nmore'; sleep 30";
        let joined = every_fold_closed(script, "$ y");
        joined.go(Motion::Down, 1);
        joined.fold(Fold::Close);
        told_until(&joined, "more");
        joined.keep(Instant::now());
        let newest = ["d", "e", "+-- 2 lines: $ x", "m", "n", "more"];
        assert_eq!(read(&joined), newest, "from a closed fold's last line");
        // And a fold key moves no view from under a cursor that's
        // the cell's, which is on its screen's first row here with
        // lines scrolled off over it.
        let script = "stty -echo; i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
                      printf '\\033[Hup'; sleep 30";
        let (joined, _, _) = shown(script, "up");
        joined.stand(true);
        let was = read(&joined);
        joined.fold(Fold::CloseAll);
        assert_eq!(read(&joined), was, "a fold key moved the view");
    }

    #[test]
    fn a_view_he_reads_with_folds_closed_stays_on_its_rows_while_the_cell_goes_on() {
        let script = format!(
            "stty -echo; printf 'a\\nb\\n{BOXED}'; read -r go; printf '\\nmore'; \
             read -r go; printf '\\nyet'; read -r go; printf '\\nend'; sleep 30"
        );
        let joined = every_fold_closed(&script, "$ last");
        let all = ["a", "b", "one", CLOSED, "two", LAST];
        assert_eq!(read(&joined), all, "every row the cell drew");
        // Up on the first line, which the screen's own view of its
        // newest ends under, he's held on the rows shown.
        joined.go(Motion::Up, 5);
        let first = ((0, 0), "a".to_owned());
        assert_eq!(stood(&joined), first, "up five rows");
        told_until(&joined, "more");
        joined.keep(Instant::now());
        let held = (all.map(String::from).to_vec(), first, 1);
        assert_eq!((read(&joined), stood(&joined), joined.back()), held);
        // A search typed from a row drawn up from under the screen's
        // own view, and given up, leaves him on it.
        joined.go(Motion::Down, 5);
        let was = stood(&joined);
        assert_eq!(was.1, LAST, "down five rows");
        let typed = Seek::Tries {
            said: String::new(),
            back: false,
        };
        joined.seek(&typed);
        joined.seek(&Seek::Drops);
        assert_eq!(stood(&joined), was, "a search given up moved him");
        told_until(&joined, "yet");
        joined.keep(Instant::now());
        // The line added takes the view on, as far as the margin
        // under his cursor asks.
        let under = ["one", CLOSED, "two", LAST, "more", "yet"];
        assert_eq!(
            (read(&joined), joined.back()),
            (under.map(String::from).to_vec(), 0)
        );
        // From the last line the cell is followed again.
        joined.go(Motion::Down, 5);
        assert_eq!((stood(&joined).1.as_str(), joined.back()), ("yet", 0));
        told_until(&joined, "end");
        joined.keep(Instant::now());
        let newest = [CLOSED, "two", LAST, "more", "yet", "end"];
        assert_eq!(read(&joined), newest, "followed");
        assert_eq!(stood(&joined).1, "end", "the cursor wasn't taken along");
    }

    #[test]
    fn a_search_given_up_with_folds_closed_leaves_the_view_it_was_typed_over() {
        let script = format!(
            "stty -echo; i=1; while [ $i -le 20 ]; do echo line $i; i=$((i+1)); done; \
             printf '{BOXED}'; sleep 30"
        );
        let joined = every_fold_closed(&script, "$ last");
        joined.go(Motion::Up, 12);
        let was = (read(&joined), stood(&joined));
        assert_eq!(was.1.1, "line 12", "up twelve rows");
        // What's typed is shown where it's found, under a fold that
        // leaves the window rows to fill from over the screen's own
        // view, and the search counts its way back from that view.
        let typed = Seek::Tries {
            said: "two".to_owned(),
            back: false,
        };
        joined.seek(&typed);
        assert!(
            read(&joined).contains(&"two".to_owned()),
            "what's found isn't shown"
        );
        joined.seek(&Seek::Drops);
        assert_eq!((read(&joined), stood(&joined)), was, "given up");
    }

    #[test]
    fn a_window_on_the_newest_is_filled_from_over_it_with_folds_closed_and_follows_on() {
        let script = format!(
            "stty -echo; printf 'a\\nb\\nc\\nw\\n{BOXED}'; read -r go; printf '\\nmore'; sleep 30"
        );
        let joined = every_fold_closed(&script, "$ last");
        let newest = ["c", "w", "one", CLOSED, "two", LAST];
        assert_eq!(read(&joined), newest, "on the newest");
        assert_eq!(joined.back(), 0, "the screen left its newest");
        // What the cell says next is followed as it was.
        joined.write(b"\n".to_vec());
        awaits(&joined, "the cell's next word", |joined| {
            row(joined, 5) == "more"
        });
        joined.stand(true);
        let followed = ["w", "one", CLOSED, "two", LAST, "more"];
        assert_eq!(read(&joined), followed, "a line later");
        assert_eq!(stood(&joined), ((4, 5), "more".into()));
        // What's found on a row drawn from over the screen's own is
        // lit: the one he's on, and the other.
        let sought = Seek::Keeps {
            said: "w".to_owned(),
            back: true,
        };
        assert_eq!(joined.seek(&sought), Some(Found::At(None)));
        assert_eq!(stood(&joined), ((1, 3), "two".into()));
        let lights = (vec![(0, 0)], vec![(1, 3)]);
        assert_eq!(lit(&joined), lights, "a match drawn down isn't lit");
        // With the folds open his row isn't left at the screen's
        // edge: the view goes after it as after any jump.
        joined.go(Motion::Up, 1);
        assert_eq!(stood(&joined).1, CLOSED, "up from the answer");
        assert!(joined.fold(Fold::OpenAll), "no fold was opened");
        let open = ["w", "one", "$ ran this", "", "and this", "two"];
        assert_eq!(read(&joined), open, "with every fold open");
        let ((_, row), reads) = stood(&joined);
        assert_eq!((row, reads.as_str()), (2, "$ ran this"), "where he is");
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
