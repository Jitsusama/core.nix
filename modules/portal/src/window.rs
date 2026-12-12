//! The window: one cell's own terminal the full width, the portal's one
//! line under it, and nothing beside either. It hears three things on one
//! channel, the window's terminal (keys, a paste, a new size), the cell's
//! screen (it drew, it asked its terminal something, it went) and the
//! node (a cell moved), and after each it draws the whole window again as
//! one frame, of which only the squares that changed reach the terminal.
//! A frame is handed to the terminal from a thread of its own (`handed`),
//! and none is drawn while the terminal has yet to take the last, so a
//! slow terminal holds no key of his behind a frame. What it says aside
//! from its frames, a copy, a title, a bell, goes the same way apart
//! from them, and is written whole though the window closes.
//! The finder floats over the cell and opens another in its place
//! (`finding`), which is the only way what the window shows changes.
//!
//! Long because what the window holds is one struct every part of it
//! reads, told here with the loop that hears for it, the terminal it
//! takes and gives back, and the frames it hands over; what more it does
//! is in the modules under `window/`, and its cases in `window/tests/`.

use std::fmt;
use std::io::{self, Write, stdout};
use std::panic::{self, PanicHookInfo};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use alacritty_terminal::event::Event as Said;
use alacritty_terminal::term::ClipboardType;
use alacritty_terminal::vte::ansi::{NamedColor, Rgb};
use crossterm::clipboard::CopyToClipboard;
use crossterm::cursor::{Hide, SetCursorStyle, Show};
use crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, EnableBracketedPaste, EnableFocusChange,
    Event, KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::style::{Color, Print, ResetColor};
use crossterm::terminal::{
    self, DisableLineWrap, EnableLineWrap, EndSynchronizedUpdate, EnterAlternateScreen,
    LeaveAlternateScreen, SetTitle,
};
use crossterm::{Command, csi, execute, queue};
use daemon_serve::watch::Held;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::again::{self, Began};
use crate::band::Band;
use crate::buffers::Buffers;
use crate::cell::{Joined, Size};
use crate::cells::{self, Cell, Order, Standing, Waits};
use crate::chords;
use crate::clipboard;
use crate::far::{self, Far};
use crate::frame::{Caret, Frame, Shape};
use crate::handed::Handed;
use crate::journal::{self, Journal, Weight};
use crate::keys;
use crate::last::Last;
use crate::line::{self, Says};
use crate::looks::answer::{self, Pointed, Tell};
use crate::menu;
use crate::modes::{Does, Mode, Modes, Span, Step};
use crate::mouse;
use crate::newer::Newer;
use crate::node::Heard;
use crate::opener::{self, Open};
use crate::reach::{self, Answered, Asked, Reach, Sprouting};
use crate::seen::Seen;
use crate::shell::{self, Back};
use crate::shows::Shows;
use crate::theme::Theme;
use crate::verbs;
use crate::wrote::Written;

mod finding;
mod focus;
mod messages;
mod named;
mod pasting;
mod recording;
mod seeking;
mod selecting;
mod typing;
mod waiting;

use finding::{Awaiting, Beheld, Finding};
use recording::Recorded;
use terminal_kit::layout::{one_line, width};
use terminal_kit::{Exit, Failure};
use waiting::Waiting;

/// The least time between two frames, so a cell pouring out lines is
/// drawn as often as a screen shows and no oftener.
const PACE: Duration = Duration::from_millis(8);
/// The most things heard before a frame is drawn whatever is still
/// waiting, so a cell that never pauses can't hold the window still.
const HEARD: usize = 512;

/// The most lines of a join's last words a failure says.
const SAID: usize = 3;

/// One thing the window hears.
pub enum Told {
    /// Something the window's terminal said, and when it was read: a
    /// key is timed by when it was pressed, however long the window
    /// took to hear it.
    Terminal(Event, Instant),
    /// Something a cell's screen said, with which of the window's joins
    /// it was of.
    Cell(u64, Said),
    Node(Heard),
    /// The node's answer about one cell.
    Reach(Answered),
    /// The time came that the window asked to be woken at, with
    /// nothing else heard first.
    Woke(Instant),
    /// The window's terminal has taken the last frame handed to it,
    /// or couldn't be written to.
    Took(io::Result<()>),
    /// A signal asked the window to close.
    Stop,
    /// The window's terminal can no longer be read.
    Deaf,
    /// One of the portal's own threads broke.
    Broke,
    /// How opening a page a look points at went, or how telling
    /// its session he saw it did.
    Opened(Pointed),
    /// What the clipboard here held when he pressed Ctrl+V over a
    /// cell on another machine.
    Pasted(clipboard::Read),
}

/// What a window opens on.
pub struct Opens {
    pub cell: Cell,
    /// The words that join the cell.
    pub words: Vec<String>,
    /// The node's cells, as the watch first said them.
    pub held: Held,
    pub theme: Theme,
    /// The node the cells are read from, asked again for each cell the
    /// finder looks at or opens.
    pub reach: Reach,
    /// How the window came by the cell.
    pub came: Came,
    /// The addresses of the cells passed over for this one as it was
    /// picked, which couldn't be joined.
    pub shut: Vec<String>,
    /// Whether the window's terminal tells Shift+Escape from Escape:
    /// which key takes the keys from the cell, and so which chord the
    /// line names for it, one the terminal delivers.
    pub tells: bool,
    /// Since when each cell that needs Joel has, where it was read
    /// from the node before the window opened, as it is to pick the
    /// cell a bare portal opens on; none where it's yet to be read,
    /// which the window then asks as it opens.
    pub waits: Option<Waits>,
    /// Where the cell he was in last is kept, for the next bare
    /// portal to open on.
    pub last: Last,
    /// Where the cell shown is said to the desktop's shell, so its
    /// bell stays quiet for a cell he is looking at.
    pub shows: Shows,
    /// What he has seen of each cell, by which the finder lists the
    /// ones that changed since.
    pub seen: Seen,
    /// The folder pi keeps its sessions' logs in on this machine,
    /// where the search across the cells reads what each wrote; none
    /// where nothing names one, and no cell is then found by it.
    pub logs: Option<PathBuf>,
}

/// How a window came by the cell it opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// Joel named it.
    Named,
    /// He named none, and this one needs him: the keys are the cell's
    /// once he could have read it.
    Needing,
    /// He named none and none needs him: it's the cell he was in last,
    /// with no finder over it, since he left from it. He didn't name
    /// it this time, so the keys are its own once he could have read
    /// it, as they are a cell's that needs him.
    Back,
    /// He named none, none needs him and the cell he was in last is
    /// gone or was never kept: it's the first listed, and the
    /// finder floats over it from the start, since nothing says it's
    /// the cell he came for.
    Listed,
}

/// How a window ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Joel closed it; the cell runs on.
    Left,
    /// He asked for the portal installed now to be started in its
    /// place, on the cell it showed ([`crate::again`]); the cell
    /// runs on.
    Again,
    /// It asked the same of itself, a newer portal installed and
    /// he away from it (focus.rs), the keys the cell's where he
    /// left it `typing`, and its terminal in `front` where it kept
    /// the focus and nothing of his had reached it; the cell runs
    /// on.
    Renewed { typing: bool, front: bool },
    /// A signal stopped it; the cell runs on.
    Stopped,
    /// Its terminal could no longer be read; the cell runs on.
    Lost,
    /// One of the portal's own threads broke, which said how as it did.
    Broke,
    /// The join ended by itself.
    Went {
        /// The code its program ended with, or none where a signal
        /// killed it.
        code: Option<i32>,
        /// The last line it left on the cell's screen, which is where
        /// a join that fails says why.
        said: String,
    },
}

pub struct Window<Out: Write> {
    /// Where its frames are written, each ended by a flush.
    out: Out,
    /// Where what it says to its terminal aside from them is written,
    /// a copy for his clipboard, a title, a bell: flushed as each
    /// thing is heard, so it's on its way whatever comes of a frame.
    aside: Out,
    theme: Theme,
    cell: Cell,
    held: Held,
    /// What he said to cells through the node, as its watch says it;
    /// nothing until the node first answers that watch.
    said: Held,
    /// Whether the node is answering, so the counts are now's.
    answering: bool,
    joined: Joined,
    modes: Modes,
    columns: u16,
    rows: u16,
    last: Option<Frame>,
    /// What the window's terminal is asked to report of its keys now.
    asked: KeyboardEnhancementFlags,
    /// How much of the mouse the window's terminal is asked to say
    /// now: none of it until the first frame asks.
    pointer: mouse::Asked,
    /// The code the join's program ended with.
    went: Option<i32>,
    /// How that end is said to the shell, where it wasn't a good one
    /// (shell.rs, `cut`).
    cut: Option<i32>,
    /// How the join shown ended by itself, kept while another buffer
    /// is asked for in its place, with what the line says of it once
    /// that one is shown: the window ends so only where none opens.
    gone: Option<(Ended, Vec<String>)>,
    /// The buffers whose joins ended so under this window. None is
    /// turned to as another ends, or two that the node still lists
    /// would be opened in turn for ever; one he opens himself is
    /// as any other again.
    lapsed: Vec<String>,
    /// Where what the window shows him is said to the login's journal,
    /// which is nowhere until the window is held on a terminal.
    journal: Journal,
    /// Which join this is of the window's, counted from its first, so
    /// what a join left behind says is told from what this one does.
    join: u64,
    /// Where a join's screen says what it says.
    tell: Sender<Told>,
    /// Where the node is asked about a cell.
    asks: Sender<Asked>,
    /// Where the thread that watches a cell's session is told which
    /// cell the finder's choice rests on, or that it rests on none.
    looks: Sender<Option<Cell>>,
    /// Where the node is asked since when the cells that need Joel
    /// have: a thread apart from the one asked about a cell, where
    /// each thing asked gives way to the next, so a cell he looks at
    /// never takes the place of the waits nor they of it.
    reads: Sender<Asked>,
    /// Where the node is asked what every cell's session keeps above
    /// its prompt, on a third thread, so neither of the others' asks
    /// gives way to it nor it to them.
    gathers: Sender<Asked>,
    /// Where the node is asked how its sessions stand, for the
    /// buffers it holds no cell for, on a thread of its own as the
    /// lines are.
    states: Sender<Asked>,
    /// Where the sessions whose logs are read for what they wrote are
    /// sent, by id, on a thread that reads this machine's files and
    /// asks the node nothing.
    recalls: Sender<Vec<String>>,
    /// The folder pi keeps its sessions' logs in on this machine, by
    /// which a buffer with no cell knows whether its session's
    /// record is here to read (`finding::became`).
    logs: Option<PathBuf>,
    /// What each session wrote, as its log was last read: kept while
    /// the window is, since reading it again reads what was added.
    wrote: Written,
    /// Where what the node is asked of the cells with no log on
    /// this machine is sent, the words typed and their sessions, on
    /// a thread that waits on the node for them alone.
    afar: Sender<far::Ask>,
    /// What the node last answered of those cells, and which they
    /// are.
    far: Far,
    /// Where the cells Joel said to close are sent to be closed, on a
    /// thread where nothing gives way: each one sent is closed.
    closing: Sender<Vec<Cell>>,
    /// Where the cells he closed and said to bring back are sent,
    /// each with what the desktop's shell reopens it by, on a thread
    /// where nothing gives way either.
    reopening: Sender<Vec<(Cell, Back)>>,
    /// Where new work he said to start is sent, on a thread where
    /// nothing gives way either, and the cells started that the
    /// window has yet to show (finding/sprouting.rs).
    sprouting: Sender<Sprouting>,
    awaited: Awaiting,
    /// What places the cells in the finder's list, as the node last said:
    /// the turns its cells took and the waits its sessions say.
    order: Order,
    waiting: Waiting,
    /// What time it is, in seconds since 1970, by which a wait is said
    /// as so long.
    clock: fn() -> i64,
    finding: Finding,
    /// The address of a cell asked for, while the node is asked how
    /// it's joined.
    opening: Option<String>,
    /// Until when the name of the cell shown stands over its screen,
    /// while it does: a moment from when the window came to show it.
    named: Option<Instant>,
    /// What asked for the cell last asked for.
    by: By,
    /// The cell this window showed before the one it shows now: where
    /// back goes, as an editor's alternate buffer.
    before: Option<Cell>,
    /// The addresses of the cells next asked for that couldn't be
    /// opened, in the order asked, until a cell is shown or Joel does
    /// anything else: next goes on from the last and round to none of
    /// them, so a cell that can't be opened hides none after it and
    /// isn't asked for over and over.
    passed: Vec<String>,
    /// What is kept of the looks he came to cells for
    /// (finding/pointing.rs).
    beheld: Beheld,
    /// The cells he opened, each under its number, as his editor's
    /// buffers: what `:ls` lists and `:b`, `:bn` and `:bp` go
    /// between. Those the realm's last window kept come first, then
    /// the cell this one opened on where it wasn't among them.
    buffers: Buffers,
    /// The addresses of the cells that couldn't be opened when last
    /// asked for, each until it opens: the line names the key to the
    /// next only while a cell needs him that isn't one of them.
    shut: Vec<String>,
    /// Whether the cell this window opened on with its keys its own,
    /// which he didn't name, the one that needs Joel or the one he was
    /// in last, has yet to draw anything while they are. A cell on
    /// another machine draws when its dial is answered, however long
    /// after the window opened, and a key pressed at a screen still
    /// empty was meant for nothing on it.
    /// What a join writes that leaves the screen empty, a mode set or
    /// a question put to the terminal, draws nothing; the line says
    /// the wait and the key that ends it.
    unread: bool,
    /// The chord the line names for taking the keys from the cell.
    leaves: Option<String>,
    /// Where the cell he was in last is kept: each cell this window
    /// gives the keys to, as it's given them.
    where_he_was: Last,
    /// Where the cell shown is said to the desktop's shell while the
    /// window's terminal has the focus.
    shows: Shows,
    /// Whether the window's terminal has the focus, and what the
    /// cell shown has been told of it (focus.rs).
    focus: focus::Focus,
    /// Whether a newer portal is installed than this window runs,
    /// which the line says at its right.
    newer: Newer,
    /// What he has seen of each cell: the turn each had last taken
    /// as this window showed it.
    seen: Seen,
    /// The record of the cell's session, while it's shown in the
    /// cell's place (`recording`).
    recorded: Recorded,
    /// The program that opens a page on the desktop this portal
    /// runs on, or none where it runs on none (opener.rs).
    opener: Option<&'static str>,
    /// Where a page to open is sent, on a thread that waits on the
    /// opener in the window's place.
    browses: Sender<Open>,
    /// How the clipboard of the desktop this portal runs on is
    /// read, for Ctrl+V over a cell on another machine.
    clipboard: pasting::Clipboard,
    /// Where what tells a session he saw its look is sent, on a
    /// thread that waits on the node in the window's place.
    lowers: Sender<Tell>,
    /// Each page handed to the opener that hasn't ended, by its
    /// address and in the order handed, with what waits on its
    /// ending well to be sent there (`opened`).
    lowering: Vec<(String, Option<Tell>)>,
}

/// What asked for a cell to be opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// The finder's Return, on a cell he chose from a list: where he
    /// is from when it's shown, as a cell he named is.
    Return,
    /// `:Sprout`, on the cell of the work he started: where he is
    /// from when it's shown, as one he chose from a list is.
    Made,
    /// The leader's b and the command line's, which show a cell he
    /// has yet to be in.
    Back,
    /// A buffer he asked for before its cell was up, shown once the
    /// node holds it: as the command line's, at no key of his then.
    Up,
    /// The leader's n, which goes on past a cell that couldn't be
    /// opened.
    Next,
    /// The command line's `:bn` and `:bp`, which go on past such a
    /// cell as the leader's n does.
    Along,
}

/// The room the cell has in a window: all of it but the portal's line.
/// Whether an event is something Joel does, and not what the terminal
/// says of its focus, which the cell shown may or may not ask for.
fn his(event: &Event) -> bool {
    match event {
        Event::Key(key) => key.kind != KeyEventKind::Release,
        Event::Paste(_) => true,
        _ => false,
    }
}

/// What each thread that asks the node for the window answers by: its
/// answer told to the window, which once closed hears nothing more.
fn answers(tell: &Sender<Told>) -> impl Fn(Answered) + Send + Sync + 'static {
    let tell = tell.clone();
    move |answered| {
        let _ = tell.send(Told::Reach(answered));
    }
}

/// Has the window told what the cell of its join `join` says. A
/// window that has closed hears nothing more.
fn hears(tell: &Sender<Told>, join: u64) -> impl Fn(Said) + Send + Sync + 'static {
    let tell = tell.clone();
    move |said| {
        let _ = tell.send(Told::Cell(join, said));
    }
}

/// How the window ends at what ends it whatever else stands: a
/// signal, a terminal it can no longer read, or a thread of its
/// own that broke. Nothing for anything else it hears.
fn ends_it(told: &Told) -> Option<Ended> {
    match told {
        Told::Stop => Some(Ended::Stopped),
        Told::Deaf => Some(Ended::Lost),
        Told::Broke => Some(Ended::Broke),
        _ => None,
    }
}

/// Has the window told what came back of a look he opened, as `of`
/// names it. A window that has closed hears nothing more.
fn pointed<Went: 'static>(
    tell: &Sender<Told>,
    of: fn(Went) -> Pointed,
) -> impl Fn(Went) + Send + 'static {
    let tell = tell.clone();
    move |went| {
        let _ = tell.send(Told::Opened(of(went)));
    }
}

/// The rows under the cell, as his editor has them: the line, and
/// below it the row a command, a place asked for or a search is
/// typed on. They're the window's whatever the keys do, so the cell
/// is never resized as one opens.
pub(super) const UNDER: u16 = 2;

fn room(columns: u16, rows: u16, square: (u16, u16)) -> Size {
    Size {
        columns: columns.max(1),
        rows: rows.saturating_sub(UNDER).max(1),
        square,
    }
}

impl<Out: Write> Window<Out> {
    /// Joins the cell in a window of `columns` by `rows`, drawing on
    /// `out` and saying what's no part of a frame on `aside`, with
    /// everything its screen says handed to `tell`.
    ///
    /// # Errors
    ///
    /// The words that join the cell couldn't be run.
    pub fn open(
        (out, aside): (Out, Out),
        opens: Opens,
        (columns, rows): (u16, u16),
        square: (u16, u16),
        tell: Sender<Told>,
    ) -> io::Result<Self> {
        let joined = Joined::start(&opens.words, room(columns, rows, square), hears(&tell, 0))?;
        let recorded = Recorded::of(&opens.reach.node.socket);
        let asks = reach::asking(opens.reach.clone(), answers(&tell));
        let looks = reach::looking(opens.reach.clone(), answers(&tell));
        let reads = reach::asking(opens.reach.clone(), answers(&tell));
        let gathers = reach::asking(opens.reach.clone(), answers(&tell));
        let states = reach::asking(opens.reach.clone(), answers(&tell));
        let recalls = reach::recalling(opens.logs.clone(), answers(&tell));
        let afar = reach::recalling_afar(opens.reach.clone(), answers(&tell));
        let closing = reach::closing(opens.reach.clone(), answers(&tell));
        let reopening = reach::reopening(answers(&tell));
        let browses = opener::opening(pointed(&tell, Pointed::Page));
        let lowers = answer::telling(opens.reach.node.clone(), pointed(&tell, Pointed::Seen));
        let sprouting = reach::sprouting(opens.reach.clone(), answers(&tell));
        let order = Order::of(&opens.held, opens.waits.clone());
        let waiting = Waiting::opened(opens.waits.map(|_| cells::wants(&opens.held)));
        let mut window = Self {
            out,
            aside,
            theme: opens.theme,
            cell: opens.cell,
            held: opens.held,
            said: Held::default(),
            answering: true,
            joined,
            modes: Modes::telling(opens.tells),
            columns,
            rows,
            last: None,
            asked: keys::asked_of_terminal(alacritty_terminal::term::TermMode::empty()),
            pointer: mouse::Asked::Nothing,
            went: None,
            cut: None,
            gone: None,
            lapsed: Vec::new(),
            journal: Journal::default(),
            join: 0,
            clipboard: pasting::Clipboard::telling(&tell, &opens.reach),
            beheld: Beheld::telling(&tell, &opens.reach.node),
            tell,
            asks,
            looks,
            reads,
            gathers,
            states,
            recalls,
            logs: opens.logs,
            wrote: Written::new(),
            afar,
            far: Far::default(),
            closing,
            reopening,
            sprouting,
            awaited: Awaiting::default(),
            order,
            waiting,
            clock: cells::now,
            finding: Finding::default(),
            opening: None,
            named: None,
            by: By::Back,
            before: None,
            passed: Vec::new(),
            buffers: Buffers::default(),
            shut: opens.shut,
            unread: matches!(opens.came, Came::Needing | Came::Back),
            leaves: chords::leaving(opens.tells),
            where_he_was: opens.last,
            shows: opens.shows,
            focus: focus::Focus::taken(Instant::now()),
            newer: Newer::default(),
            seen: opens.seen,
            recorded,
            opener: opener::here(|name| std::env::var(name).ok()),
            browses,
            lowers,
            lowering: Vec::new(),
        };
        if opens.came == Came::Named {
            window.shows.begun_on(&window.cell.address);
        }
        // Before the first frame, so a bell rung as the window opens
        // on a cell finds it said.
        window.shows.keep(&window.cell.address);
        window.takes_up_buffers();
        let at = |kept: &str| window.where_he_was.beside(kept);
        window.modes.takes_up_lines(at("history"), at("searches"));
        window.sees();
        window.read_waits();
        if opens.came != Came::Named {
            // The terminal's keys are read from here on, and stamped as
            // they're read, so what was typed before the window was
            // there to read comes stamped within a moment of this.
            window.modes.opened_unnamed(Instant::now());
        }
        if opens.came == Came::Listed {
            // As the leader's f leaves it, the keys the finder's, but
            // with its choice on the cell it floats over, which isn't
            // the first listed where that one couldn't be joined.
            window.modes.mode = Mode::Find(String::new());
            window.choose(Step::Shown);
        }
        if opens.came != Came::Listed {
            // The cell a window opens on is where he is from here,
            // though the keys are the window's as over every cell it
            // shows; but not one the finder floats over, which the
            // portal only guessed at. Given the keys later it's kept
            // anew, since another window of the realm's may have kept
            // its own meanwhile.
            window.where_he_was.keep(&window.cell.address);
            window.where_he_was.taken();
        }
        window.stand();
        Ok(window)
    }

    /// Gives the cell's screen the window's own cursor while the keys
    /// are the window's, and takes it away while they're the cell's:
    /// asked after anything that can move the keys or put another cell
    /// in the window, so the screen shown always has it or hasn't as
    /// the mode says.
    fn stand(&self) {
        self.joined.stand(self.modes.mode != Mode::Cell);
        // The cell may have drawn since the window last looked, and
        // cleared the lines he was reading to draw them again.
        self.joined.keep(Instant::now());
    }

    /// Takes one thing heard, and says how the window ended if that
    /// ended it.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub fn hear(&mut self, told: Told) -> io::Result<Option<Ended>> {
        // A window he comes back to is where he is again, though the
        // keys never left its cell while he was in another, and it
        // names its cell again: he types as he arrives.
        let came_back = match &told {
            Told::Terminal(Event::FocusGained, at) => Some(*at),
            _ => None,
        };
        let woke = match &told {
            Told::Woke(at) => Some(*at),
            _ => None,
        };
        self.hears_the_focus(&told);
        let (typed, by) = (self.types_to_the_cell(), typing::by(&told));
        // A note that changes at a key of the window's own is said
        // to the journal with that key, and any other with none.
        let (key, noted) = (
            typing::key(&told, &self.modes.mode),
            self.modes.note.clone(),
        );
        let ended = self.heard(told);
        if self.modes.note != noted {
            self.journal.keyed(key);
        }
        self.says_who_he_types_to(typed, by);
        self.says_the_focus();
        self.reads_newer();
        // A join that ended with its session ends the window after
        // all where the buffer asked for in its place didn't open:
        // the node refused it, its join failed or Escape left it.
        let ended = match ended {
            Ok(None) if self.opening.is_none() => Ok(self.gone.take().map(|(went, _)| went)),
            ended => ended,
        };
        // A newer portal takes this one's place while he is away.
        let ended = match ended {
            Ok(None) if woke.is_some_and(|at| self.begins_again(at)) => {
                let (typing, front) = (self.types_to_the_cell(), self.focus.has);
                Ok(Some(Ended::Renewed { typing, front }))
            }
            ended => ended,
        };
        // Which cell the window is on is said looked at or not.
        self.shows.runs_on(&self.cell.address);
        // The cell shown is said for as long as he looks at a window
        // still open on one, and whichever cell that has come to be.
        // A record over it is what he looks at, and its cell isn't.
        let changed = if self.focus.has && matches!(ended, Ok(None)) && !self.reads_a_record() {
            self.shows.keep(&self.cell.address)
        } else {
            self.shows.gone()
        };
        // And the journal says each change, so a bell rung for a cell
        // can be judged by what the shell had been told by then.
        if changed {
            let (looks, keys) = (self.shows.looked(), self.focus.has);
            self.journal.looked(&self.cell, looks, keys);
        }
        if matches!(ended, Ok(Some(Ended::Went { .. }))) {
            self.where_he_was.forget(&self.cell.address);
        } else {
            if let Some(at) = came_back {
                self.where_he_was.taken();
                self.names_the_cell(at);
            }
            self.keeps_where_he_is();
        }
        self.record_kept();
        self.rows_kept();
        self.ends_kept();
        self.shut_kept();
        self.stand();
        self.selection_kept();
        // Whatever came of the window by it: a copy made as a cell
        // ends, or yanked just before he closes the window, is his.
        self.aside.flush()?;
        ended
    }

    /// Keeps the cell shown as the one he was in last while the keys
    /// are its own. A cell the portal showed him, the keys still the
    /// window's, isn't one he was in: the finder floats over a cell
    /// the portal guessed at, and next and back show a cell for him to
    /// read before he says anything to it. The one a window opens on
    /// with no finder over it, that he chose by Return in a list, or
    /// that `:Sprout` opened for work he started, is kept as it's
    /// shown.
    fn keeps_where_he_is(&mut self) {
        if self.modes.mode == Mode::Cell {
            self.where_he_was.keep(&self.cell.address);
        } else {
            self.where_he_was.taken();
        }
    }

    /// Notes the turn the cell shown has last taken as one he has
    /// seen: as the window opens on it, as it takes another cell's
    /// place, and at each turn it takes while it's the one shown.
    /// Whatever the keys are, it's before him: a cell he only reads
    /// has still been read.
    pub(super) fn sees(&mut self) {
        let turn = self.order.turns.get(&self.cell.address);
        self.seen.saw(&self.cell.address, turn.map(String::as_str));
    }

    /// Notes the last turn of a cell he asked for as one he has seen
    /// where it's listed as changed and was refused for having
    /// nothing to join: there's no more of it to show him, and the
    /// node says its record for a day past its end, through which it
    /// would stay listed. One that's only out of reach may yet be
    /// shown, and isn't noted; nor is one no window has shown, which
    /// a note would list as changed at the next turn it took.
    pub(super) fn sees_gone(&mut self, address: &str, refused: &Failure) {
        let turn = self.order.turns.get(address).map(String::as_str);
        if refused.exit == Exit::NotFound && self.seen.changed(address, turn) {
            self.seen.saw(address, turn);
        }
    }

    fn heard(&mut self, told: Told) -> io::Result<Option<Ended>> {
        match told {
            Told::Stop | Told::Deaf | Told::Broke => return Ok(ends_it(&told)),
            Told::Terminal(Event::Resize(columns, rows), _) => {
                (self.columns, self.rows) = (columns, rows);
                // A new size of letter comes as a new size of window,
                // so each square's dots are asked again.
                self.joined.resize(room(columns, rows, square()));
                self.last = None;
                self.floats();
                self.settled();
            }
            Told::Terminal(event, at) if self.nobody_s(&event, at) => {}
            Told::Terminal(event, at) => {
                let Some(event) = mouse::over(event, self.joined.size().rows) else {
                    return Ok(None);
                };
                self.moved_on(&event);
                let his = his(&event);
                let selecting = self.modes.selects().is_some();
                let does = self.modes.take(&event, self.joined.mode(), at);
                // Next goes on past a cell that couldn't be opened
                // only while he does nothing else between: any other
                // key of his, one the window does nothing with
                // included, and the leader he presses before its n
                // or the bracket before its b left out.
                // Nor is a command being typed anything else: `:bn`
                // run again goes on as the leader's n pressed again.
                let goes_on = does
                    .iter()
                    .any(|does| matches!(does, Does::Next | Does::Along { .. }));
                let naming = matches!(self.modes.mode, Mode::Command(_));
                if his && !goes_on && !naming && !self.modes.goes() {
                    self.passed.clear();
                }
                for does in self.recording(does) {
                    match does {
                        Does::Send(bytes) => self.joined.write(bytes),
                        Does::Go(motion, times) => self.joined.go(motion, times),
                        Does::Point { column, row } => self.joined.point(column, row),
                        Does::Scroll(by) => self.scrolls(by),
                        Does::Fold(fold) => self.folds(fold),
                        Does::Seek(seek) => self.seeks(&seek),
                        Does::Select(span) => self.selects(span, selecting),
                        Does::Yank => self.yanks()?,
                        Does::Yanks(taken, times) => self.yanks_from_normal(taken, times)?,
                        Does::YanksTo(_) | Does::YanksOnto(..) => self.yanks_to(&does)?,
                        Does::OtherEnd | Does::Reselect | Does::Object(..) => self.reselects(&does),
                        Does::Opens => self.opens_what_it_beheld(),
                        Does::Pick => self.picks(),
                        Does::Repick => self.picks_again(),
                        Does::Copy(count) => self.copies(count)?,
                        Does::End(count) => self.ends(count),
                        Does::Close => self.closes(),
                        Does::Undo(closes) => self.undoes(closes),
                        Does::Again(rows) => self.ends_again(rows),
                        Does::Leave | Does::Restart => return Ok(Some(asked_to_end(&does))),
                        Does::Choose(step) => self.choose(step),
                        Does::Open => self.open_chosen(),
                        Does::Outline => self.outlines(),
                        Does::Keys => self.lists_keys(),
                        Does::Part { back, times } => self.joined.part(back, times),
                        Does::Jump(_) | Does::Mark(_) => self.jumps(&does),
                        Does::Out => self.out(),
                        Does::Side(pages) => self.pages_side(pages),
                        Does::Back => self.back(),
                        Does::Alternate => self.alternate(),
                        Does::Next => self.next(),
                        other => self.buffer(other),
                    }
                }
                self.settled();
            }
            Told::Cell(join, said) if self.in_record(join) => return self.record_said(join, said),
            Told::Cell(join, said) if join == self.join => {
                self.first_drawn(&said);
                return self.said(said);
            }
            // A join the window left says nothing it still hears.
            // Which sessions ended for good is a waiting line's to
            // hear (coming.rs): a window open on a cell shows none.
            Told::Cell(..) | Told::Node(Heard::Ends(_)) => {}
            Told::Reach(answered) => self.answered(answered)?,
            Told::Opened(went) => self.opened(went),
            Told::Pasted(read) => self.pasted(read),
            Told::Woke(at) => self.woke(at),
            Told::Took(wrote) => wrote?,
            Told::Node(Heard::Answer(answer)) => {
                let counted = self.in_the_counts_place();
                self.held.took(&answer);
                // Before the node is said to answer again, so one
                // just back from a silence is told from one that
                // never fell silent.
                self.buffers_heard();
                self.answering = true;
                match cells::at(&self.held, &self.cell.address) {
                    Some(cell) => self.cell = cell,
                    // A cell the node no longer holds stands as nothing
                    // it last said, and is counted among no others.
                    None => self.cell.standing = Standing::Unsaid,
                }
                // A note may say how many need him, as that no other
                // cell does. Once what the counts say changes, that's
                // the news and the note is old.
                if self.in_the_counts_place() != counted {
                    self.modes.counted();
                }
                self.order.turns = cells::turns(&self.held);
                self.cells_moved();
            }
            Told::Node(Heard::Said(answer)) => {
                self.said.took(&answer);
                self.found_again();
            }
            Told::Node(Heard::Silent) => {
                // No count is known now, which the line says in a
                // note's place once the note speaks of them.
                if std::mem::take(&mut self.answering) {
                    self.modes.counted();
                }
            }
        }
        Ok(None)
    }

    /// Notes the first thing drawn by a cell he didn't name, once its
    /// screen holds something to read: he can read it from now, so
    /// what he types is his once half a second has passed with
    /// nothing typed, as it is after any cell opens. Where he has
    /// pressed Escape at the empty screen meanwhile the keys are his
    /// already, and nothing is held.
    fn first_drawn(&mut self, said: &Said) {
        if self.unread && matches!(said, Said::Wakeup) && self.joined.shows() {
            self.unread = false;
            self.modes.opened_unnamed(Instant::now());
            // Until now the line said that nothing typed was kept.
            self.says_its_ask();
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
            Said::Title(title) => self.title(&title)?,
            Said::ResetTitle => self.title_by_the_cell()?,
            Said::Bell => queue!(self.aside, Print('\u{7}'))?,
            Said::ClipboardStore(ClipboardType::Clipboard, text) => {
                queue!(self.aside, CopyToClipboard::to_clipboard_from(text))?;
            }
            Said::ClipboardStore(ClipboardType::Selection, text) => {
                queue!(self.aside, CopyToClipboard::to_primary_from(text))?;
            }
            Said::ChildExit(status) => {
                self.went = status.code();
                self.cut = shell::cut(status);
            }
            Said::Exit => {
                let went = Ended::Went {
                    code: self.went,
                    said: self.last_said(),
                };
                return Ok(self.outlives(went));
            }
            // The clipboard is never read out to a cell: what Joel
            // copied is his until he pastes it.
            Said::ClipboardLoad(..)
            | Said::Wakeup
            | Said::MouseCursorDirty
            | Said::CursorBlinkingChange => {}
        }
        Ok(None)
    }

    /// The last words on the cell's screen at its newest: its last few
    /// lines that hold anything, as one, since a failure is often said
    /// in more than one. A line too long for the window is read whole
    /// where the screen wrapped it, for as many rows as lines are said.
    fn last_said(&self) -> String {
        let lines = self.joined.lines(SAID);
        let said: Vec<&str> = lines
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect();
        said[said.len().saturating_sub(SAID)..].join("; ")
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

    /// How many cells need Joel and how many are stuck, as the node
    /// last said; none while it isn't answering.
    fn counts(&self) -> Option<(usize, usize)> {
        self.answering.then(|| cells::wanting(&self.held))
    }

    /// Titles the window's terminal: the portal's mark, a space and the
    /// words, a cell's name or the title its own program set, so
    /// whatever reads the title knows the portal runs here and which
    /// cell it shows; the launcher lists the portal's keys over a
    /// terminal titled so. A terminal whose theme holds no such mark is
    /// titled by the words alone. Both come from outside, the words
    /// from the cell or the node and the mark from the theme's file,
    /// and go to the terminal with nothing in them that could end the
    /// title and be read as more. A terminal given back is titled no
    /// more, as it's written nothing more: its own title is back on
    /// it by then, and nothing would put that back a second time.
    pub(super) fn title(&mut self, words: &str) -> io::Result<()> {
        let words = one_line(words);
        let mark = one_line(self.theme.mark(&["portal"]));
        let titled = match (&*mark, &*words) {
            ("", words) => words.to_owned(),
            (mark, "") => mark.to_owned(),
            (mark, words) => format!("{mark} {words}"),
        };
        queue!(self.aside, SetTitle(titled))
    }

    /// Titles the terminal by the cell shown: as the window opens, as
    /// another cell takes its place, and as a cell's own program puts
    /// back the title it found, which was none. The words are what the
    /// cell's program titled it last, as the node holds that, so the
    /// title reads from the first as it will once the program says it
    /// through the join, pi's letter and all: dictation and the
    /// launcher know the program in a portal by what follows the mark.
    /// A cell the node holds no title for is titled by its name.
    pub(super) fn title_by_the_cell(&mut self) -> io::Result<()> {
        let words =
            cells::titled(&self.held, &self.cell.address).unwrap_or_else(|| self.cell.name.clone());
        self.title(&words)
    }

    /// What decides the words in the counts' place: the counts, and
    /// whether the cell shown is among each, since the line leaves it
    /// out of what it says.
    fn in_the_counts_place(&self) -> (Option<(usize, usize)>, bool, bool) {
        let standing = self.cell.standing;
        let among = (standing == Standing::NeedsYou, standing == Standing::Stuck);
        (self.counts(), among.0, among.1)
    }

    /// The line the cell's own program says it would draw under
    /// itself and draws none of, as the node holds it now: the
    /// portal's line says it. A record is no cell's screen, and its
    /// line says nothing of the line of the cell under it, as it
    /// says nothing of how that cell stands.
    fn own_line(&self) -> line::Footer {
        match self.record_says() {
            Some(_) => line::Footer::default(),
            None => line::Footer::of(cells::footer(&self.held, &self.cell.address)),
        }
    }

    /// What the line says now, the keys in `mode`, `beside` the
    /// note said at its right, where one is, and `pi` the cell's own
    /// line where the portal is the one to say it.
    fn says<'a>(
        &'a self,
        mode: line::Mode<'a>,
        beside: Option<&'a [String]>,
        pi: line::Pi<'a>,
    ) -> Says<'a> {
        Says {
            mode,
            standing: self.shown_stands(),
            // A note on the line names the chord to Normal in its own
            // words where it says one, and twice is once too many.
            leaves: self.leaves.as_deref().filter(|_| beside.is_none()),
            back: self.joined.back(),
            found: self.joined.found(),
            picked: self.rows_picked().or_else(|| self.joined.picked()),
            wanting: self.counts(),
            note: beside,
            whole: false,
            newer: self.newer.stands(),
            pi,
        }
    }

    /// Reads whether a newer portal is installed than this window
    /// runs, no oftener than the read allows, and has the journal
    /// say so the once it's first found: the line says it from the
    /// next frame on.
    fn reads_newer(&mut self) {
        if let Some(found) = self.newer.read(Instant::now()) {
            self.journal.newer(&found.to_string_lossy());
        }
    }

    /// The whole window as it should read now.
    pub fn frame(&self) -> Frame {
        let mut frame = Frame::new(self.columns, self.rows);
        let cursor = self.joined.draw(&mut frame);
        self.joined.light(&mut frame, &self.lit());
        self.name_over(&mut frame);
        if self.rows <= UNDER {
            // A window with no row over those two is all the cell's.
            frame.caret = cursor;
            return frame;
        }
        let mode = match &self.modes.mode {
            // The line names no mode under the finder, whose own prompt
            // says where the keys go.
            Mode::Cell => line::Mode::Cell,
            Mode::Find(_) => line::Mode::Finder,
            // Rows selected are whole lines selected, and named so.
            Mode::Listed(_) if self.modes.selects_rows() => line::Mode::Selecting(Span::Lines),
            Mode::Listed(_) => line::Mode::List,
            Mode::Normal => self
                .modes
                .selects()
                .map_or(line::Mode::Normal, line::Mode::Selecting),
            Mode::Command(typed) if self.modes.places() => line::Mode::Place(typed),
            Mode::Command(typed) => line::Mode::Command(typed),
            Mode::Search { typed, back } => line::Mode::Search { typed, back: *back },
        };
        let row = self.rows - UNDER;
        // The leader's verbs are named in a float once it has waited,
        // and on the line where the window has no room for one.
        // There they're one part, said whole or not at all as no other
        // note is: half of them would name a verb as though it were
        // the only one.
        let unfloated = self.modes.lists() && !verbs::draw(&mut frame, row, &self.theme);
        let verbs = unfloated.then(|| [verbs::on_a_line().join(&line::separator(&self.theme))]);
        // At a cell he didn't name that has yet to draw the keys are
        // his in name only: the line says what the empty screen is
        // and that nothing typed does anything, which nothing else
        // would.
        let waits = self.unread.then(|| self.joining());
        let note = verbs
            .as_ref()
            .map(<[String; 1]>::as_slice)
            .or(self.modes.note.as_deref())
            .or(waits.as_deref())
            .or(self.rests());
        // A note is said on the row under the line, as his editor's
        // messages are, so what the line says of the cells never
        // gives way to one. While that row is typed on it's the
        // typing's, and a note isn't said: only what a place is
        // asked for still is, at the line's right, which says what
        // work the place is for.
        let (beside, under) = match mode {
            line::Mode::Place(_) => (note, None),
            line::Mode::Command(_) | line::Mode::Search { .. } => (None, None),
            _ => (None, note),
        };
        let own = self.own_line();
        line::draw(
            &mut frame,
            row,
            &self.says(mode, beside, own.pi()),
            &self.theme,
        );
        let at = self.modes.caret();
        let typing = line::typed(&mut frame, row + 1, mode, at, &self.theme);
        if let Some(note) = under {
            line::noted(&mut frame, row + 1, note, verbs.is_some(), &self.theme);
        }
        frame.caret = match self.modes.mode {
            // The cell's own cursor while the keys are its, and the
            // window's own, which the screen draws in its place, once
            // they're the window's.
            Mode::Cell | Mode::Normal => cursor,
            Mode::Command(_) | Mode::Search { .. } => {
                // A command line opened from the finder's list has
                // the list beneath it still, and the caret is the
                // line's all the same.
                if self.sought().is_some() {
                    self.float(&mut frame);
                }
                self.suggests(&mut frame, row, typing.unwrap_or(0));
                typing.map(|column| Caret {
                    column,
                    row: row + 1,
                    shape: Shape::Bar,
                    blinks: false,
                })
            }
            Mode::Find(_) | Mode::Listed(_) => self.float(&mut frame),
        };
        frame
    }

    /// Lists what could finish the command line over the line's
    /// row, `under`, where the row typed on has its caret on the
    /// square `caret`: each row's word over the word it would
    /// finish, which what's typed of it ends at the caret.
    fn suggests(&self, frame: &mut Frame, under: u16, caret: u16) {
        let (Some(menu), Mode::Command(typed)) = (self.modes.suggested(), &self.modes.mode) else {
            return;
        };
        let finishing = typed.get(menu.from..self.modes.caret());
        let finishing = finishing.unwrap_or_default();
        let wide = u16::try_from(width(finishing)).unwrap_or(u16::MAX);
        menu::draw(frame, under, caret.saturating_sub(wide), &menu, &self.theme);
    }

    /// Draws the window as it should read now over what it last drew.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub fn draw(&mut self) -> io::Result<()> {
        // What was said aside before anything was heard, the title
        // the window opens with, goes ahead of its first frame.
        self.aside.flush()?;
        let wanted = keys::asked_of_terminal(self.joined.mode());
        if wanted != self.asked {
            queue!(
                self.out,
                PopKeyboardEnhancementFlags,
                PushKeyboardEnhancementFlags(wanted)
            )?;
            self.asked = wanted;
        }
        let pointer = mouse::asked_of_terminal(self.joined.mode());
        if pointer != self.pointer {
            queue!(self.out, pointer)?;
            self.pointer = pointer;
        }
        let frame = self.frame();
        // What this frame tells him that the last didn't is kept where
        // it can be read once the line has moved on.
        self.journal.drawn(&self.cell, self.modes.note.as_deref());
        self.tells();
        if let Some(why) = self.modes.unkept() {
            self.journal.failed(&why);
        }
        frame.draw_over(self.last.as_ref(), &mut self.out)?;
        self.last = Some(frame);
        Ok(())
    }
}

/// Whether the window's terminal is taken now, so it's given back once
/// however many ways out are taken at once: a panic gives it back from
/// its hook, and then again as the window's frame unwinds. And so no
/// part of a frame is written to one given back, whose title is its
/// own again by then.
static TAKEN: AtomicBool = AtomicBool::new(false);

/// Writes one part of what the window handed over to its terminal,
/// where it's still the window's, and says whether it was.
fn part(part: &[u8]) -> io::Result<bool> {
    // The lock the terminal is given back under: a part is written
    // wholly before that, or not at all. Whether it's still taken is
    // asked under the lock, and said given back before the lock is
    // waited for, so a panic that gives it back waits out the one
    // part being written and no other.
    part_while(&TAKEN, &mut stdout().lock(), part)
}

/// Writes `part` to `out` and says so, where the terminal is still
/// `taken`; where it isn't, writes nothing and says that.
fn part_while(taken: &AtomicBool, out: &mut impl Write, part: &[u8]) -> io::Result<bool> {
    if !taken.load(Ordering::SeqCst) {
        return Ok(false);
    }
    out.write_all(part)?;
    out.flush()?;
    Ok(true)
}

/// Asks the terminal to keep its title on its stack, and to put back
/// the one it kept: xterm's own two, which a terminal with no stack
/// of titles passes over. Crossterm has a command for neither, so
/// both are one here, written after crossterm's own introducer as its
/// commands are.
enum OwnTitle {
    Keep,
    PutBack,
}

impl Command for OwnTitle {
    fn write_ansi(&self, written: &mut impl fmt::Write) -> fmt::Result {
        written.write_str(match self {
            Self::Keep => csi!("22;0t"),
            Self::PutBack => csi!("23;0t"),
        })
    }
}

/// The window's terminal, taken for as long as this is held: raw, on its
/// other screen, saying pastes, focus and keys apart, its title kept
/// for it while the window sets its own; and given back as it was when
/// this is dropped, however the window ends, saying nothing of the
/// mouse, which the window's first frame asks it for.
struct Terminal;

impl Terminal {
    fn take() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        TAKEN.store(true, Ordering::SeqCst);
        let taken = Self;
        execute!(
            stdout(),
            OwnTitle::Keep,
            EnterAlternateScreen,
            // Every square is written where it goes, so nothing here
            // wraps; with wrapping off, a character the terminal draws
            // wider than it was counted can't spill onto the row below,
            // the portal's own line among them.
            DisableLineWrap,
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
        if !TAKEN.swap(false, Ordering::SeqCst) {
            return;
        }
        // A frame cut short leaves its update open and its last pen
        // set, so both end before anything else is said. The keyboard's
        // flags are the other screen's own, so they go before it does.
        // Nothing can be said of a terminal that won't be written to,
        // so a failure here is left. The lock is the one each part of
        // a frame is written under, and no part is written once the
        // terminal is said given back, as it was above: whatever part
        // was being written is whole before this, a title in it too,
        // and nothing follows what's written here.
        let mut out = stdout().lock();
        let _ = execute!(
            out,
            EndSynchronizedUpdate,
            ResetColor,
            PopKeyboardEnhancementFlags,
            mouse::Asked::Nothing,
            DisableFocusChange,
            DisableBracketedPaste,
            EnableLineWrap,
            SetCursorStyle::DefaultUserShape,
            Show,
            LeaveAlternateScreen,
            OwnTitle::PutBack
        );
        let _ = terminal::disable_raw_mode();
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        Self::give_back();
        // A panic on another thread may be giving the terminal back
        // from its hook still, under this lock, while the part being
        // written is taken: waited for here, so the window's thread
        // doesn't leave, and the process end, with the terminal half
        // given back.
        drop(stdout().lock());
    }
}

/// What a panic says, as the process had it said before a window opened.
type Spoken = Arc<dyn Fn(&PanicHookInfo) + Send + Sync>;

/// The process's word on a panic, changed for as long as this is held:
/// the terminal is given back before the panic says what broke, or its
/// words would be drawn on a screen about to go, and the window is told,
/// since a panic on a thread that isn't the window's would otherwise
/// leave it drawing on the screen just given back. Dropped, it puts back
/// what was there, so nothing later is said through a window long gone.
struct Hooked(Spoken);

impl Hooked {
    fn set(tell: Sender<Told>) -> Self {
        let said: Spoken = Arc::from(panic::take_hook());
        let before = Arc::clone(&said);
        panic::set_hook(Box::new(move |broke| {
            Terminal::give_back();
            before(broke);
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Broke);
        }));
        Self(said)
    }
}

impl Drop for Hooked {
    fn drop(&mut self) {
        // A thread that is panicking may not change the hook, and would
        // end the process trying, with what broke never said. The hook
        // is left as it is then: the terminal is already given back, and
        // the window it tells has gone.
        if thread::panicking() {
            return;
        }
        let said = Arc::clone(&self.0);
        panic::set_hook(Box::new(move |broke| said(broke)));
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
/// `tell` the way to say more. It gives the address of the cell the
/// window showed last, which the finder may have changed, with how it
/// ended: an error where the terminal couldn't be taken or written to,
/// or the words that join the cell couldn't be run.
pub fn run(
    opens: Opens,
    tell: &Sender<Told>,
    told: &Receiver<Told>,
) -> (String, io::Result<Ended>) {
    let mut shown = opens.cell.address.clone();
    let ended = hold(opens, tell, told, &mut shown);
    let (weight, how) = journalled(&ended);
    Journal::login(std::env::var_os(journal::ELSEWHERE)).ended(&shown, weight, &how);
    (shown, ended)
}

impl Ended {
    /// Whether the window ended for a portal to be started in its
    /// place, and then how that one is begun.
    #[must_use]
    pub fn starts_another(&self) -> Option<Began> {
        match self {
            Self::Again => Some(Began::Asked),
            &Self::Renewed { typing, front } => Some(Began::Away { typing, front }),
            _ => None,
        }
    }
}

/// How a window ends that he asked to end: closed, or with the
/// portal started again in its place.
fn asked_to_end(does: &Does) -> Ended {
    if *does == Does::Restart {
        Ended::Again
    } else {
        Ended::Left
    }
}

/// How a window's end is said to the journal, and how much it matters
/// there: an end he asked for is said as any day's, a join that ended
/// by itself other than well is odd, and a window that broke or lost
/// its terminal failed.
fn journalled(ended: &io::Result<Ended>) -> (Weight, String) {
    match ended {
        Ok(Ended::Left) => (Weight::Said, "he closed it".to_owned()),
        Ok(Ended::Again) => (Weight::Said, "he started it again".to_owned()),
        Ok(Ended::Renewed { front, .. }) => {
            let away = if *front {
                "nothing of his in fifteen minutes"
            } else {
                "he away"
            };
            let how = format!("it started again by itself, a newer one installed and {away}");
            (Weight::Said, how)
        }
        Ok(Ended::Stopped) => (Weight::Said, "a signal stopped it".to_owned()),
        Ok(Ended::Lost) => {
            let how = "its terminal could no longer be read";
            (Weight::Failed, how.to_owned())
        }
        Ok(Ended::Broke) => {
            let how = "one of the ostiole's own threads broke";
            (Weight::Failed, how.to_owned())
        }
        Ok(Ended::Went { code, said }) => {
            let weight = if *code == Some(0) {
                Weight::Said
            } else {
                Weight::Odd
            };
            let with = code.map_or_else(|| "by a signal".to_owned(), |code| format!("with {code}"));
            (
                weight,
                format!("its join ended {with}, last saying: {said}"),
            )
        }
        Err(why) => (Weight::Failed, format!("it couldn't be held: {why}")),
    }
}

/// The next thing the window hears: that its time came, where it asked
/// to be woken at one and nothing else came first. None once nobody is
/// left to tell it anything.
fn heard_next(told: &Receiver<Told>, wakes: Option<Instant>) -> Option<Told> {
    let Some(at) = wakes else {
        return told.recv().ok();
    };
    // A time already come is said before anything that waits, so a
    // cell that never stops talking can't keep the window from it.
    let now = Instant::now();
    if now >= at {
        return Some(Told::Woke(now));
    }
    match told.recv_timeout(at.saturating_duration_since(now)) {
        Ok(told) => Some(told),
        Err(RecvTimeoutError::Timeout) => Some(Told::Woke(Instant::now())),
        Err(RecvTimeoutError::Disconnected) => None,
    }
}

/// When something the terminal said counts as read: at `began` while
/// it was among what the terminal already held as the reading started,
/// and at `now` from the first time nothing was `waiting`, after which
/// nothing is held from before however much waits again.
fn read_at(held: &mut bool, waiting: bool, began: Instant, now: Instant) -> Instant {
    *held = *held && waiting;
    if *held { began } else { now }
}

/// Says to `tell` each signal that asks the portal to go, from a thread
/// of its own that lasts as long as the portal does. Asked twice, it
/// says each signal twice, which stops what hears it no more than once.
///
/// # Errors
///
/// The signals couldn't be asked for.
pub fn stops(tell: Sender<Told>) -> io::Result<()> {
    let mut signals = Signals::new([SIGTERM, SIGHUP, SIGINT])?;
    thread::spawn(move || {
        for _ in signals.forever() {
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Stop);
        }
    });
    Ok(())
}

/// Reads the terminal on a thread of its own, and says to `tell` each
/// thing it reads with when it was read, and that it's deaf once the
/// terminal can't be read. What the terminal already held as the
/// reading starts is said as read at `began`: it was typed no later
/// than that, however late a busy machine lets the thread get to it,
/// and a key is taken for typed ahead by when it was read.
pub fn reads(tell: Sender<Told>, began: Instant) {
    thread::spawn(move || {
        let mut held = true;
        loop {
            // Asked before each read, until once nothing was waiting.
            let waiting = held && event::poll(Duration::ZERO).unwrap_or(false);
            let Ok(event) = event::read() else {
                break;
            };
            let at = read_at(&mut held, waiting, began, Instant::now());
            if tell.send(Told::Terminal(event, at)).is_err() {
                return;
            }
        }
        let _ = tell.send(Told::Deaf);
    });
}

/// Holds the window to its end, keeping `shown` the address of the cell
/// it shows.
fn hold(
    opens: Opens,
    tell: &Sender<Told>,
    told: &Receiver<Told>,
    shown: &mut String,
) -> io::Result<Ended> {
    // From before the window opens, so what the terminal held from
    // while it started counts as typed before it did.
    let began = Instant::now();
    // Before the size is read, so the cell is joined at the size the
    // window comes to, and held past the terminal's giving back.
    let band = Band::take(|name| std::env::var(name).ok());
    let size = terminal::size()?;
    // The cell is joined before the terminal is taken, so words that
    // can't be run are said on the screen Joel typed them on.
    let takes = tell.clone();
    let hands = Handed::to(part, move |wrote| {
        // A window that has closed hears nothing more.
        let _ = takes.send(Told::Took(wrote));
    });
    let outs = (hands.frames, hands.asides);
    let reach = opens.reach.clone();
    let mut window = Window::open(outs, opens, size, square(), tell.clone())?;
    window.journal = Journal::login(std::env::var_os(journal::ELSEWHERE));
    window.newer = Newer::among(std::env::var_os("PATH"));
    window.journal.opened(&window.cell);
    window.journal.sized(&window.cell, size, band.came());
    let said = [again::AWAY, again::FRONT].map(std::env::var_os);
    if let Began::Away { typing, front } = Began::read(said[0].as_deref(), said[1].as_deref()) {
        let own = std::env::current_exe().ok();
        let build = own.as_deref().and_then(again::build);
        window.began_again(began, build, typing, front);
    }
    stops(tell.clone())?;
    let _hooked = Hooked::set(tell.clone());
    let _terminal = Terminal::take()?;
    reads(tell.clone(), began);
    window.title_by_the_cell()?;
    let ended = Frames::held(&mut window, told, shown);
    // Before the terminal is given back, which follows as this
    // returns: what he copied last is written, and no more of a frame
    // than the part the terminal is taking.
    hands.closes.close();
    if let Some(how) = window.cut {
        // A join that ended badly by itself is said to the shell,
        // which offers the cell again where its way was cut under a
        // session another machine runs on. The cell's last screen
        // stays up meanwhile: the terminal goes back as this returns.
        let session = reach.session(&window.cell).ok();
        let named = std::env::var(shell::NAMED).unwrap_or_default();
        shell::join_ended(&window.cell, session.as_ref(), how, &named);
    }
    ended
}

/// The window's frames, one with its terminal at a time: none is
/// drawn while the terminal has yet to take the last, since a frame
/// written to a terminal slow to take it would wait there, and every
/// key of his behind it. What's heard meanwhile is drawn as one once
/// the last is taken.
struct Frames {
    /// Whether the terminal has yet to take the last frame drawn.
    untaken: bool,
    /// Whether anything was heard since that frame that the next is
    /// to show.
    owed: bool,
    drawn: Instant,
}

impl Frames {
    /// Draws the window frame by frame until it ends, and says how.
    fn held<Out: Write>(
        window: &mut Window<Out>,
        told: &Receiver<Told>,
        shown: &mut String,
    ) -> io::Result<Ended> {
        // A window just opened shows a cell he may not have named.
        window.names_the_cell(Instant::now());
        // One that has yet to draw says first that it has, and what
        // it asks once it shows.
        if !window.unread {
            window.says_its_ask();
        }
        let mut frames = Self::first(window)?;
        loop {
            if let Some(ended) = frames.turn(window, told, shown)? {
                return Ok(ended);
            }
        }
    }

    /// Draws the window's first frame.
    fn first<Out: Write>(window: &mut Window<Out>) -> io::Result<Self> {
        window.draw()?;
        Ok(Self {
            untaken: true,
            owed: false,
            drawn: Instant::now(),
        })
    }

    /// Hears what the window is told next and what follows it close
    /// behind, keeping `shown` the address of the cell it shows, and
    /// draws a frame of it where the terminal has taken the last. It
    /// says how the window ended, where that ended it.
    fn turn<Out: Write>(
        &mut self,
        window: &mut Window<Out>,
        told: &Receiver<Told>,
        shown: &mut String,
    ) -> io::Result<Option<Ended>> {
        // Everything already waiting is heard before a frame is drawn,
        // and a frame waits out its pace for what follows close behind.
        // With nobody left to tell it anything the window is done, rather
        // than drawing for ever.
        let Some(first) = heard_next(told, window.wakes()) else {
            return Ok(Some(Ended::Left));
        };
        let mut next = Some(first);
        let mut heard = 0;
        while let Some(one) = next.take() {
            // That a frame was taken changes nothing the next would
            // show, so it asks for none by itself.
            if matches!(one, Told::Took(_)) {
                self.untaken = false;
            } else {
                self.owed = true;
            }
            let ended = window.hear(one);
            if *shown != window.cell.address {
                shown.clone_from(&window.cell.address);
            }
            if let Some(ended) = ended? {
                return Ok(Some(ended));
            }
            heard += 1;
            if heard >= HEARD {
                break;
            }
            next = told
                .recv_timeout(PACE.saturating_sub(self.drawn.elapsed()))
                .ok();
        }
        if self.owed && !self.untaken {
            window.draw()?;
            (self.owed, self.untaken) = (false, true);
            self.drawn = Instant::now();
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
