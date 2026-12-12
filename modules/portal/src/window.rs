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
//! Long because the window's tests sit with the loop they drive, each
//! joining a shell on a pseudo-terminal of its own.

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
    /// left it `typing`; the cell runs on.
    Renewed { typing: bool },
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
            beheld: Beheld::default(),
            buffers: Buffers::default(),
            shut: opens.shut,
            unread: matches!(opens.came, Came::Needing | Came::Back),
            leaves: chords::leaving(opens.tells),
            where_he_was: opens.last,
            shows: opens.shows,
            focus: focus::Focus::taken(),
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
        let ended = self.heard(told);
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
                let typing = self.types_to_the_cell();
                Ok(Some(Ended::Renewed { typing }))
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
                        Does::YanksTo(to) => self.yanks_to(to)?,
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
            Self::Renewed { typing: false } => Some(Began::Standing),
            Self::Renewed { typing: true } => Some(Began::Typing),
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
        Ok(Ended::Renewed { .. }) => {
            let how = "it started again by itself, a newer one installed and he away";
            (Weight::Said, how.to_owned())
        }
        Ok(Ended::Stopped) => (Weight::Said, "a signal stopped it".to_owned()),
        Ok(Ended::Lost) => {
            let how = "its terminal could no longer be read";
            (Weight::Failed, how.to_owned())
        }
        Ok(Ended::Broke) => {
            let how = "one of the portal's own threads broke";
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
    let how = Began::read(std::env::var_os(again::AWAY).as_deref());
    if how != Began::Asked {
        let own = std::env::current_exe().ok();
        let build = own.as_deref().and_then(again::build);
        window.began_again(began, build, how == Began::Typing);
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
mod tests {
    use std::sync::mpsc;

    use crossterm::event::{
        KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    use serde_json::{Value, json};
    use test_pace::Timed;

    use super::*;
    use crate::cells::Standing;
    use crate::crossing;
    use crate::finder;
    use crate::frame::Looks;
    use crate::handed::{self, Closes, PART};
    use crate::language;
    use crate::last::State;
    use crate::line::parted;
    use crate::node::Node;
    use crate::sprout::{Sprout, Started};

    /// How long an idle host may take over a shell's first words.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// The time a window under test reads: noon on 8 December 2026, in
    /// seconds since 1970, so a wait is as long whenever the test runs.
    const NOW: i64 = 1_796_731_200;

    struct Opened {
        window: Window<Vec<u8>>,
        told: Receiver<Told>,
        /// What the window asks the node, which a test answers itself.
        asked: Receiver<Asked>,
        /// The cell it has the node's thread watch, or none.
        looked: Receiver<Option<Cell>>,
        /// The waits it asks the node for, answered the same way.
        read: Receiver<Asked>,
        /// Each time it asks the node for every cell's lines.
        gathered: Receiver<Asked>,
        /// Each time it asks the node how its sessions stand.
        weighed: Receiver<Asked>,
        /// The sessions whose logs it has read, each time it asks.
        recalled: Receiver<Vec<String>>,
        /// What it has the node asked of cells with no log here.
        asked_afar: Receiver<far::Ask>,
        /// The cells it has the node's thread close, each time it does.
        closed: Receiver<Vec<Cell>>,
        /// The cells it has the shell's thread bring back, likewise.
        reopened: Receiver<Vec<(Cell, Back)>>,
        /// What it has asked of new work, each thing in its turn.
        sprouted: Receiver<Sprouting>,
        /// Each page it has had opened, which a test opens none of.
        browsed: Receiver<Open>,
        /// Each read of the clipboard it has asked, likewise.
        copied: Receiver<clipboard::Ask>,
        /// Each picture it has had sent to a cell's machine, likewise.
        sent: Receiver<crossing::Ask>,
        /// Each session it has had told he saw its look, likewise.
        lowered: Receiver<Tell>,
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

    /// A node that is nowhere, for a window whose test asks it nothing.
    fn nowhere() -> Reach {
        Reach {
            node: Node {
                socket: "/nowhere/node.sock".into(),
                realm: None,
            },
            socket: None,
        }
    }

    /// A cell that reads two lines and says both, so a Return typed
    /// into it that shouldn't have been shows as a line too many.
    const TWICE: &str =
        "echo the mirror; echo ready; read -r a; read -r b; echo got [$a][$b]; sleep 30";

    /// A window whose finder chose the mirror two seconds ago by the
    /// keys' clock, and that clock's now: what the node then answers is
    /// long after the Return that chose.
    fn chose_the_mirror_long_ago() -> (Opened, Instant) {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.type_in("mirror");
        let now = Instant::now();
        let chose = now
            .checked_sub(Duration::from_secs(2))
            .expect("a clock two seconds old");
        opened.returns(chose);
        (opened, now)
    }

    fn opened(script: &str) -> Opened {
        opened_in(script, (60, 9))
    }

    fn opened_in(script: &str, size: (u16, u16)) -> Opened {
        came_in(script, size, Came::Named)
    }

    /// A window on the gate, which it came by as `came` says.
    fn came_in(script: &str, size: (u16, u16), came: Came) -> Opened {
        window_on(opens_on(script, came), size)
    }

    /// A window on what `opens` says, heard by the test alone.
    fn window_on(opens: Opens, size: (u16, u16)) -> Opened {
        let (tell, told) = mpsc::channel();
        let outs = (Vec::new(), Vec::new());
        let mut window = Window::open(outs, opens, size, (0, 0), tell).expect("a shell joins");
        // The thread that asks a node ends as its window lets it go.
        let (asks, asked) = mpsc::channel();
        window.asks = asks;
        let (looks, looked) = mpsc::channel();
        window.looks = looks;
        let (reads, read) = mpsc::channel();
        window.reads = reads;
        let (gathers, gathered) = mpsc::channel();
        window.gathers = gathers;
        let (states, weighed) = mpsc::channel();
        window.states = states;
        let (recalls, recalled) = mpsc::channel();
        window.recalls = recalls;
        let (afar, asked_afar) = mpsc::channel();
        window.afar = afar;
        let (closing, closed) = mpsc::channel();
        window.closing = closing;
        let (reopening, reopened) = mpsc::channel();
        window.reopening = reopening;
        let (sprouting, sprouted) = mpsc::channel();
        window.sprouting = sprouting;
        // No test opens a page: what a window would is read here,
        // and it has no opener until a test says it runs on a desk.
        let (hands, browsed) = mpsc::channel();
        window.browses = hands;
        window.opener = None;
        // Nor does one read a clipboard: what a window would ask of
        // it is read here, once a test says it runs on a desk.
        let (reads, copied) = mpsc::channel();
        window.clipboard.asks = reads;
        window.clipboard.with = None;
        let (sends, sent) = mpsc::channel();
        window.clipboard.sends = sends;
        let (lowers, lowered) = mpsc::channel();
        window.lowers = lowers;
        window.clock = || NOW;
        Opened {
            window,
            told,
            asked,
            looked,
            read,
            gathered,
            weighed,
            recalled,
            asked_afar,
            closed,
            reopened,
            sprouted,
            browsed,
            copied,
            sent,
            lowered,
        }
    }

    /// What a window on the gate opens on, joined by a shell's script.
    fn opens_on(script: &str, came: Came) -> Opens {
        let held = held("moving");
        Opens {
            cell: cells::at(&held, "GATE01").expect("it's held"),
            words: ["sh".to_owned(), "-c".to_owned(), script.to_owned()].to_vec(),
            held,
            theme: Theme::of(
                &[],
                &[
                    ("separator", "\u{b7}"),
                    ("waitsOnJoel", "W"),
                    ("cursor", ">"),
                ],
            ),
            reach: nowhere(),
            came,
            shut: Vec::new(),
            tells: true,
            // The mirror, which needs him from the start, says no time.
            waits: Some(Waits::new()),
            last: Last::default(),
            shows: Shows::default(),
            seen: Seen::default(),
            logs: None,
        }
    }

    /// The node's answer that a cell has nothing to join.
    fn refuses(opened: &Opened, address: &str) -> Told {
        let cell = cells::at(&opened.window.held, address).expect("it's held");
        let refused = Failure::new(Exit::NotFound, format!("{address} has nothing to join"));
        Told::Reach(Answered::Words(Box::new(cell), Err(refused)))
    }

    /// The three capitals the line names Normal by, which open it.
    const NORMAL: &str = "NOR";

    /// Whether a line reads as Normal's: it opens with that mode.
    /// Under the finder's list it reads so too.
    fn names_normal(line: &str) -> bool {
        at_left(line).starts_with(NORMAL)
    }

    /// Whether the keys are the window's in Normal and its line says
    /// so. The line reads the same under the finder's list, so the
    /// window is asked its mode too.
    fn in_normal(opened: &Opened) -> bool {
        let rows = opened.rows();
        let line = rows.len().checked_sub(2).and_then(|at| rows.get(at));
        opened.window.modes.mode == Mode::Normal && line.is_some_and(|line| names_normal(line))
    }

    /// What a line says at its left: a mode where it names one, and
    /// how far back the cell is scrolled.
    fn at_left(line: &str) -> &str {
        parted(line).0
    }

    /// What a line says at its right.
    fn at_right(line: &str) -> &str {
        parted(line).1
    }

    /// What the row under the line says, the window's last: a note
    /// for the moment, or what's typed there.
    fn under(opened: &Opened) -> String {
        opened.rows().pop().unwrap_or_default()
    }

    /// Holds the line to Normal with `note` said on the row under
    /// it, whole or as the first or the last of its parts.
    fn said_in_normal(opened: &Opened, note: &str) {
        let rows = opened.rows();
        let (line, under) = (&rows[13], &rows[14]);
        let said = under == note
            || under.starts_with(&format!("{note} \u{b7} "))
            || under.ends_with(&format!(" \u{b7} {note}"));
        assert!(
            names_normal(line) && said,
            "{line:?} over {under:?} doesn't say {note:?} in Normal"
        );
    }

    /// Holds the line to Normal with `counts` last at its right and
    /// no note on the row under it.
    fn counts_in_normal(opened: &Opened, counts: &str) {
        let rows = opened.rows();
        let (line, under) = (&rows[13], &rows[14]);
        assert!(
            names_normal(line) && line.ends_with(counts) && under.is_empty(),
            "{line:?} over {under:?} doesn't say {counts:?} alone in Normal"
        );
    }

    /// Holds the window to the cell at `address`, with the keys the
    /// window's and no note said over it. The line names no cell, so
    /// the window is asked which it joined.
    fn shows_in_normal(opened: &Opened, address: &str) {
        let line = &opened.rows()[13];
        assert!(in_normal(opened), "{line:?} doesn't name Normal");
        assert_eq!(
            opened.window.cell.address, address,
            "another cell is the one shown"
        );
        assert_eq!(
            opened.window.modes.note, None,
            "a note is said over the cell: {line:?}"
        );
    }

    /// The node's answer that a cell is joined by a shell's script.
    fn joins(opened: &Opened, address: &str, script: &str) -> Told {
        let cell = cells::at(&opened.window.held, address).expect("it's held");
        let words = ["sh", "-c", script].map(str::to_owned);
        Told::Reach(Answered::Words(Box::new(cell), Ok(words.to_vec())))
    }

    impl Opened {
        /// Hears what the cell says until the window reads as `wanted`
        /// on some row, or the window ends, and gives its rows.
        fn until(&mut self, wanted: &str) -> (Vec<String>, Option<Ended>) {
            let started = Timed::start();
            loop {
                // The name over a cell just shown comes down by the
                // clock, as the window's own loop wakes it to.
                self.window.named_until(Instant::now());
                let frame = self.window.frame();
                let rows: Vec<String> = (0..frame.rows).map(|row| frame.row_text(row)).collect();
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

        /// Hears what the cell says until the window has heard it
        /// draw, which the screen can show a moment before.
        fn until_drawn(&mut self) {
            let started = Timed::start();
            while self.window.unread {
                assert!(
                    started.within(PATIENCE),
                    "the cell never drew anything: it {}",
                    started.said(PATIENCE)
                );
                if let Ok(told) = self.told.recv_timeout(Duration::from_millis(100)) {
                    self.window.hear(told).expect("it hears");
                }
            }
        }

        /// Hears what the cell says next, where it says anything
        /// within `most`.
        fn hears_for(&mut self, most: Duration) {
            if let Ok(told) = self.told.recv_timeout(most) {
                self.window.hear(told).expect("it hears");
            }
        }

        /// Tells the cell to go on, hears it until its newest reads
        /// `word`, and looks: whatever of the cell's the window has
        /// yet to hear by then, it has looked at the screen since.
        fn told_until(&mut self, word: &str) {
            self.window.joined.write(b"\n".to_vec());
            let started = Timed::start();
            let newest = |opened: &Self| opened.window.joined.lines(1);
            while !newest(self).iter().any(|line| line.trim_end() == word) {
                assert!(
                    started.within(PATIENCE),
                    "the cell never said {word}: it {}",
                    started.said(PATIENCE)
                );
                self.hears_for(Duration::from_millis(50));
            }
            self.window
                .hear(Told::Woke(Instant::now()))
                .expect("it hears");
        }

        fn press(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Option<Ended> {
            let key = Event::Key(KeyEvent::new(code, modifiers));
            let pressed = Told::Terminal(key, Instant::now());
            self.window.hear(pressed).expect("it hears")
        }

        /// Presses Return as a terminal that read it at `at` says it,
        /// so a test of a held key keeps its own clock.
        fn returns(&mut self, at: Instant) {
            self.pressed_at(KeyCode::Enter, at);
        }

        fn pressed_at(&mut self, code: KeyCode, at: Instant) {
            self.struck_at(code, KeyModifiers::NONE, at);
        }

        fn struck_at(&mut self, code: KeyCode, modifiers: KeyModifiers, at: Instant) {
            let key = Event::Key(KeyEvent::new(code, modifiers));
            let ended = self.window.hear(Told::Terminal(key, at)).expect("it hears");
            assert_eq!(ended, None, "{code:?} ended the window");
        }

        /// Hears the node answer that a cell is joined by a script.
        fn hears_joined(&mut self, address: &str, script: &str) {
            let joined = joins(self, address, script);
            self.window.hear(joined).expect("it hears");
        }

        /// Hears the node answer that a cell has nothing to join.
        fn hears_refused(&mut self, address: &str) {
            let refused = refuses(self, address);
            self.window.hear(refused).expect("it hears");
        }

        /// Gives the cell the keys as `i` does: a window opens, and
        /// shows each cell it opens, with them its own.
        fn gives(&mut self) {
            self.press(KeyCode::Char('i'), KeyModifiers::NONE);
            assert_eq!(self.window.modes.mode, Mode::Cell, "i gave no keys");
        }

        /// Takes the keys from the cell and presses the leader's verb.
        fn leads(&mut self, verb: char) {
            self.press(KeyCode::Esc, KeyModifiers::NONE);
            self.type_in(&format!(" {verb}"));
        }

        /// Types letters, each a key of its own.
        fn type_in(&mut self, letters: &str) {
            for letter in letters.chars() {
                self.press(KeyCode::Char(letter), KeyModifiers::NONE);
            }
        }

        /// The window's rows as they read now.
        fn rows(&self) -> Vec<String> {
            let frame = self.window.frame();
            (0..frame.rows).map(|row| frame.row_text(row)).collect()
        }

        /// The first of the window's rows that starts with `starts`,
        /// without the shade about it; nothing where none does.
        fn starting(&self, starts: &str) -> String {
            let rows = self.rows();
            let found = rows.iter().find(|row| row.trim().starts_with(starts));
            found.map(|row| row.trim().to_owned()).unwrap_or_default()
        }

        /// The row the caret is on, which in a finder is the row its
        /// choice rests on.
        fn rested_on(&self) -> String {
            let caret = self.window.frame().caret.expect("a caret");
            self.rows()[usize::from(caret.row)].trim().to_owned()
        }

        /// Stops the typing in a finder and closes it, as his editor
        /// closes a window.
        fn closes_the_finder(&mut self) {
            self.press(KeyCode::Esc, KeyModifiers::NONE);
            self.type_in("ZZ");
        }

        /// Stops the typing and floats the finder by the leader.
        fn finds(&mut self) {
            self.leads('f');
        }

        /// What the window has asked the node since this was last
        /// read: the cells it had watched, each as it was looked at,
        /// and then what it asked of a cell.
        fn asked(&self) -> Vec<String> {
            let looked = self.looked.try_iter().map(|looked| match looked {
                Some(cell) => format!("look {}", cell.address),
                None => "look away".to_owned(),
            });
            let asked = self.asked.try_iter().map(|asked| match asked {
                Asked::Join(cell) => format!("join {}", cell.address),
                Asked::Waits(_) => "waits".to_owned(),
                Asked::Lines => "lines".to_owned(),
                Asked::States => "states".to_owned(),
            });
            looked.chain(asked).collect()
        }

        /// The cells the window has had the node close since this was
        /// last read, by address, each time it did apart.
        fn closes(&self) -> Vec<String> {
            let named = |cells: Vec<Cell>| {
                let addresses: Vec<String> = cells.into_iter().map(|cell| cell.address).collect();
                addresses.join(" ")
            };
            self.closed.try_iter().map(named).collect()
        }

        /// What the window has had the shell reopen since this was
        /// last read, each session by its id and folder, and its
        /// fence where it ran under one, each time it did apart.
        fn reopens(&self) -> Vec<String> {
            let one = |(_, back): &(Cell, Back)| {
                let fenced = back.fence.map(|fence| format!(" under {fence}"));
                format!("{} {}{}", back.id, back.folder, fenced.unwrap_or_default())
            };
            let said = |shut: Vec<(Cell, Back)>| {
                let backs = shut.iter().map(one);
                backs.collect::<Vec<String>>().join(", ")
            };
            self.reopened.try_iter().map(said).collect()
        }

        /// The sessions whose logs the window has had read since this
        /// was last read, by id, each time it asked apart.
        fn recalls(&self) -> Vec<String> {
            let named = |mut sessions: Vec<String>| {
                sessions.sort_unstable();
                sessions.join(" ")
            };
            self.recalled.try_iter().map(named).collect()
        }

        /// What the window has had the node asked of the cells with
        /// no log here since this was last read, each ask apart.
        fn asks_afar(&self) -> Vec<far::Ask> {
            self.asked_afar.try_iter().collect()
        }

        /// How many times the window has asked the node for every
        /// cell's lines since this was last read.
        fn gathers(&self) -> usize {
            self.gathered.try_iter().count()
        }

        /// How many times the window has asked the node how its
        /// sessions stand since this was last read.
        fn states(&self) -> usize {
            self.weighed.try_iter().count()
        }

        /// The cells whose waits the window has asked the node for
        /// since this was last read, by address, each ask apart.
        fn read(&self) -> Vec<String> {
            let named = |asked| match asked {
                Asked::Waits(wants) => wants
                    .iter()
                    .map(|want| want.address.as_str())
                    .collect::<Vec<&str>>()
                    .join(" "),
                Asked::Join(_) => "a cell".to_owned(),
                Asked::Lines => "every cell's lines".to_owned(),
                Asked::States => "every session's state".to_owned(),
            };
            self.read.try_iter().map(named).collect()
        }

        /// The node's answer to the waits last asked for: since when
        /// each cell named has waited, the others saying no time.
        fn waits(&mut self, since: &[(&str, &str)]) {
            let asked = cells::wants(&self.window.held);
            let since = since
                .iter()
                .map(|(address, since)| ((*address).to_owned(), (*since).to_owned()))
                .collect();
            let answered = Answered::Waited(asked, Some(since));
            self.window.hear(Told::Reach(answered)).expect("it hears");
        }
    }

    #[test]
    fn the_leader_s_f_floats_the_finder_over_the_cell_and_colon_q_takes_it_away() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let led = Instant::now();
        opened.pressed_at(KeyCode::Char(' '), led);
        // Nothing is named until the leader has waited; then a float
        // in the window's middle names each key, over the cell, and
        // the line holds still.
        let rested = opened.rows();
        assert_eq!(rested[1..13], [""; 12], "the leader drew at once");
        opened
            .window
            .hear(Told::Woke(led + language::which_key()))
            .expect("it hears");
        let rows = opened.rows();
        let named: Vec<&str> = rows[4..8].iter().map(|row| row.trim()).collect();
        assert_eq!(
            named,
            [
                "b  back   the cell shown before",
                "f  find   any cell, by name",
                "n  next   the next cell that needs you",
                "w  close  leaves the cell running",
            ]
        );
        assert_eq!((&rows[0], &rows[13]), (&rested[0], &rested[13]));
        opened.press(KeyCode::Char('f'), KeyModifiers::NONE);
        let rows = opened.rows();
        assert_eq!(rows[0], "ready", "the cell doesn't show over the float");
        let titled = |row: &str, count: &str| {
            let row = row.trim();
            row.starts_with("Cells  ") && row.ends_with(count)
        };
        assert!(titled(&rows[2], "  2 of 2"), "{:?}", rows[2]);
        assert_eq!(rows[3].trim(), ">");
        let listed = |row: &str, name: &str, address: &str| {
            let row = row.trim();
            row.starts_with(name) && row.ends_with(address)
        };
        assert!(
            listed(&rows[5], "W The Mirror Builds  ", "  MIRROR")
                && listed(&rows[6], "Gate on a Room  ", "  GATE01"),
            "what needs Joel isn't listed first: {rows:#?}"
        );
        assert_eq!(rows[12], "", "no row of the cell shows over the line");
        assert_eq!(
            rows[13],
            format!("{}W 1", " ".repeat(57)),
            "the line names a mode under the finder, or moved"
        );
        assert_eq!(
            opened
                .window
                .frame()
                .caret
                .map(|caret| (caret.column, caret.row)),
            Some((10, 3)),
            "the caret isn't in the prompt"
        );
        opened.type_in("gate");
        let rows = opened.rows();
        assert!(titled(&rows[2], "  1 of 2"), "{:?}", rows[2]);
        assert_eq!(rows[3].trim(), "> gate");
        // Escape stops the typing and the list is his to move through;
        // Escape again does nothing, as it closes nothing of his.
        for _ in 0..2 {
            opened.press(KeyCode::Esc, KeyModifiers::NONE);
            let rows = opened.rows();
            assert_eq!(rows[3].trim(), "> gate", "Escape took the float away");
            assert!(names_normal(&rows[13]), "the list's line names a mode");
        }
        // The command line stands over the list, and its :q closes
        // the finder and leaves the window on its cell.
        opened.type_in(":q");
        let rows = opened.rows();
        assert_eq!(rows[3].trim(), "> gate", "the line took the float away");
        assert_eq!(at_left(&rows[13]), "CMD", "{:?}", rows[13]);
        assert_eq!(rows[14], ":q");
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!((caret.row, caret.shape), (14, Shape::Bar));
        let ended = opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert!(ended.is_none(), ":q over the list closed the window");
        let rows = opened.rows();
        assert_eq!(rows[2], "", ":q left the float up");
        assert!(
            names_normal(&rows[13]) && rows[14].is_empty(),
            ":q didn't go to normal"
        );
    }

    #[test]
    fn the_keys_that_page_his_editor_move_the_finder_s_choice_by_the_float_s_page() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        // Forty quiet cells more, listed after the two by their names.
        let more: Vec<serde_json::Value> = (10..50)
            .map(|nth| {
                json!({"key": format!("cell:ROW0{nth}"), "kind": "cell", "type": "session",
                    "name": format!("ROW0{nth}"), "title": format!("π - Row {nth} - world"),
                    "id": format!("r{nth}"), "standing": "quiet"})
            })
            .collect();
        let heard = Told::Node(Heard::Answer(json!({ "changed": more })));
        opened.window.hear(heard).expect("it hears");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.asked();
        let page = usize::from(finder::page(60, 23, finder::Lists::Changed));
        assert!(
            (6..19).contains(&page),
            "a page of {page} rows tells no distance from another here"
        );
        // The row a place in the list holds, past the mirror and the gate.
        let at = |place: usize| vec![format!("look ROW0{}", place + 8)];
        opened.press(KeyCode::Char('d'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), at(page / 2), "half a page down");
        opened.press(KeyCode::Char('f'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), at(page / 2 + page), "a page down");
        opened.press(KeyCode::PageUp, KeyModifiers::NONE);
        assert_eq!(opened.asked(), at(page / 2), "a page up");
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), ["look MIRROR"], "half a page up");
        // A count before half a page is that many rows, and before a
        // page that many pages. Two rows are fewer than half of any
        // page here, so a count that was dropped would show.
        opened.type_in("2");
        opened.press(KeyCode::Char('d'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), at(2), "two rows down");
        opened.type_in("2");
        opened.press(KeyCode::PageDown, KeyModifiers::NONE);
        assert_eq!(opened.asked(), at(2 + 2 * page), "two pages down");
    }

    #[test]
    fn z_held_past_closing_the_finder_leaves_the_window_open_until_pressed_anew() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Z Z closes the finder, and in normal the same pair closes
        // the window: held, the key repeats a fifth of a second on and
        // then fast, and none of that is taken for a second pair.
        let mut at = Instant::now();
        for wait in [0, 0, 200, 25, 25, 25] {
            at += Duration::from_millis(wait);
            opened.pressed_at(KeyCode::Char('Z'), at);
        }
        assert_eq!(opened.rows()[2], "", "Z Z left the float up");
        let anew = at + Duration::from_secs(1);
        let pressed = || {
            let key = KeyEvent::new(KeyCode::Char('Z'), KeyModifiers::NONE);
            Told::Terminal(Event::Key(key), anew)
        };
        assert_eq!(opened.window.hear(pressed()).expect("it hears"), None);
        assert_eq!(
            opened.window.hear(pressed()).expect("it hears"),
            Some(Ended::Left),
            "Z Z pressed anew didn't close the window"
        );
    }

    #[test]
    fn a_command_line_over_the_list_is_gone_with_a_finder_the_window_shrank_away() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(":");
        for rows in [7, 15] {
            let sized = Told::Terminal(Event::Resize(60, rows), Instant::now());
            opened.window.hear(sized).expect("it hears");
        }
        let rows = opened.rows();
        assert_eq!(rows[2], "", "a finder floats that had no room");
        assert!(in_normal(&opened), "{:?}", rows[13]);
        // The finder is gone, so this :q is the window's.
        opened.type_in(":q");
        assert_eq!(
            opened.press(KeyCode::Enter, KeyModifiers::NONE),
            Some(Ended::Left),
            ":q closed a finder that had gone"
        );
    }

    #[test]
    fn the_finder_s_list_is_moved_through_by_vim_s_keys_once_escape_stops_the_typing() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.finds();
        assert_eq!(opened.asked(), ["look MIRROR"]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The caret is a block at the chosen row, no bar in the prompt.
        let rows = opened.rows();
        let chosen = rows
            .iter()
            .position(|row| row.contains("The Mirror Builds"));
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!(
            (Some(usize::from(caret.row)), caret.shape),
            (chosen, Shape::Block)
        );
        opened.type_in("j");
        assert_eq!(opened.asked(), ["look GATE01"]);
        // Every row answers what was typed, so n goes on to the next
        // and round the list's end, which is said as a search says it.
        opened.type_in("n");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        assert_eq!(under(&opened), "search hit BOTTOM, continuing at TOP");
        opened.type_in("N");
        assert_eq!(opened.asked(), ["look GATE01"]);
        assert_eq!(under(&opened), "search hit TOP, continuing at BOTTOM");
        // The list's ends, a row by its number, and half a page.
        opened.type_in("gg");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        opened.type_in("G");
        assert_eq!(opened.asked(), ["look GATE01"]);
        opened.type_in("1G");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        opened.type_in("2gg");
        assert_eq!(opened.asked(), ["look GATE01"]);
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), ["look MIRROR"]);
        opened.press(KeyCode::Char('d'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), ["look GATE01"]);
        opened.type_in("k");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        // / finds afresh, and i takes the typing up where it stopped.
        opened.type_in("/ga");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("ite");
        assert!(
            opened.rows().iter().any(|row| row.trim() == "> gate"),
            "i didn't go on with what was typed"
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("/mir");
        assert!(
            opened.rows().iter().any(|row| row.trim() == "> mir"),
            "/ kept what was typed"
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.asked();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
    }

    #[test]
    fn minus_goes_out_to_what_the_finder_lists_and_return_goes_in_to_what_needs_him() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let asks = json!({"changed": [{"key": "cell:MIRROR", "asks": "Merge it?"}]});
        let heard = Told::Node(Heard::Answer(asks));
        opened.window.hear(heard).expect("it hears");
        opened.finds();
        // The list of every cell says what none asks.
        let asked = opened.rows().iter().any(|row| row.contains("Merge it?"));
        assert!(!asked, "the list of every cell says what one asks");
        opened.type_in("ga");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(opened.asked(), ["look MIRROR", "look GATE01"]);
        let row = Opened::starting;
        let chosen = Opened::rested_on;
        // Out a level is the list of what it lists, each with how many
        // rows it holds, the choice on the one he left, nothing typed
        // over it and no session watched.
        opened.type_in("-");
        assert_eq!(opened.asked(), ["look away"]);
        let (titled, needing) = (row(&opened, "Portal  "), row(&opened, "Needs you  "));
        assert!(titled.ends_with("  11 of 11"), "eleven lists: {titled}");
        assert!(needing.ends_with("  1"), "one needs him: {needing}");
        assert!(
            chosen(&opened).starts_with("Cells  "),
            "{}",
            chosen(&opened)
        );
        assert!(chosen(&opened).ends_with("  2"), "{}", chosen(&opened));
        assert_eq!(row(&opened, ">"), ">", "what he typed came out with him");
        // There's no further out, which the line says: the choice
        // and what's typed stay as they were.
        opened.type_in("/need");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-");
        assert_eq!(under(&opened), "nothing is further out");
        assert_eq!(row(&opened, ">"), "> need", "what he typed went");
        opened.type_in("/");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("j-");
        assert!(
            chosen(&opened).starts_with("Needs you  "),
            "{}",
            chosen(&opened)
        );
        // Return goes in to the list chosen: the cells that need him,
        // each saying what it asks, the keys the list's still.
        let went = Instant::now();
        opened.returns(went);
        assert_eq!(opened.asked(), ["look MIRROR"]);
        let titled = row(&opened, "Needs you  ");
        assert!(titled.ends_with("  1 of 1"), "one needs him: {titled}");
        let asking = chosen(&opened);
        assert_eq!(asking, "W The Mirror Builds  Merge it?  not read yet");
        let rows = opened.rows();
        let gate = rows[..23].iter().any(|row| row.contains("Gate on a Room"));
        assert!(!gate, "a cell that needs nothing is listed: {rows:#?}");
        // Return still held from going in opens nothing; pressed anew
        // it opens the cell chosen.
        opened.returns(went + Duration::from_millis(200));
        assert_eq!(opened.asked(), [""; 0], "Return held opened a cell");
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
    }

    /// The gate, the mirror and the rooms as the node says them, each
    /// having last taken a turn at `minute`.
    fn all_turned(minute: u8) -> [Value; 3] {
        [
            turned("GATE01", "Gate on a Room", "moving", minute),
            turned("MIRROR", "The Mirror Builds", "needs-you", minute),
            turned("ROOMS1", "Rooms Link to Rooms", "moving", minute),
        ]
    }

    /// Goes from the gate a window opened on to the rooms, has every
    /// cell take a turn then, the gate he left, the rooms before him
    /// and the mirror no window has shown, and gives what the finder,
    /// a level out, says of its list of the cells that changed.
    fn left_the_gate_for_a_turn(opened: &mut Opened) -> String {
        node_says(opened, &all_turned(10));
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(opened, "e ROOMS1");
        assert_eq!(opened.asked(), ["join ROOMS1"]);
        opened.hears_joined("ROOMS1", "echo at the rooms; sleep 30");
        opened.until("at the rooms");
        node_says(opened, &all_turned(30));
        opened.type_in(" f");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-");
        opened.starting("Changed  ")
    }

    /// Floats the finder again, goes a level out, and gives what it
    /// says there of its list of the cells that changed.
    fn counts_changed_a_level_out(opened: &mut Opened) -> String {
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-");
        opened.starting("Changed  ")
    }

    #[test]
    fn a_changed_cell_with_nothing_to_join_is_off_the_list_once_he_asks_for_it() {
        // Refused as out of reach it may yet be shown, and stays; as
        // having nothing to join there's no more of it to see.
        for (exit, left) in [(Exit::Unavailable, "  1"), (Exit::NotFound, "  0")] {
            let mut opened = opened_in("echo ready; sleep 30", (60, 25));
            opened.until("ready");
            let counted = left_the_gate_for_a_turn(&mut opened);
            assert!(counted.ends_with("  1"), "the gate he left: {counted}");
            opened.type_in("jj");
            opened.returns(Instant::now());
            opened.returns(Instant::now() + Duration::from_secs(2));
            let asked = opened.asked();
            assert_eq!(asked.last().map(String::as_str), Some("join GATE01"));
            let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
            let refused = Failure::new(exit, "GATE01 can't be joined");
            let told = Told::Reach(Answered::Words(Box::new(gate), Err(refused)));
            opened.window.hear(told).expect("it hears");
            let counted = counts_changed_a_level_out(&mut opened);
            assert!(counted.ends_with(left), "refused as {exit:?}: {counted}");
        }
    }

    #[test]
    fn a_cell_no_window_showed_isn_t_listed_as_changed_for_having_been_refused() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        node_says(&mut opened, &all_turned(10));
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "e MIRROR");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        let told = refuses(&opened, "MIRROR");
        opened.window.hear(told).expect("it hears");
        // He never saw the mirror, so its next turn is no change of
        // one he was in.
        node_says(&mut opened, &all_turned(30));
        let counted = counts_changed_a_level_out(&mut opened);
        assert!(
            counted.ends_with("  0"),
            "the mirror he never saw: {counted}"
        );
    }

    #[test]
    fn a_cell_he_left_is_listed_as_changed_once_it_takes_a_turn_and_until_it_s_shown_again() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let counted = left_the_gate_for_a_turn(&mut opened);
        assert!(counted.ends_with("  1"), "one he left changed: {counted}");
        opened.type_in("jj");
        let went = Instant::now();
        opened.returns(went);
        let titled = opened.starting("Changed  ");
        assert!(titled.ends_with("  1 of 1"), "the gate alone: {titled}");
        let gate = opened.rested_on();
        assert!(gate.contains("Gate on a Room"), "not the gate: {gate}");
        // Shown again it has changed no more, and the rooms he left
        // for it have taken no turn since he saw them.
        opened.returns(went + Duration::from_secs(2));
        let asked = opened.asked();
        assert_eq!(asked.last().map(String::as_str), Some("join GATE01"));
        opened.hears_joined("GATE01", "echo at the gate; sleep 30");
        opened.until("at the gate");
        let counted = counts_changed_a_level_out(&mut opened);
        assert!(counted.ends_with("  0"), "none changed now: {counted}");
        opened.type_in("jj");
        opened.returns(Instant::now() + Duration::from_secs(4));
        let none = opened.starting("no cell you were in");
        assert_eq!(none, "no cell you were in took a turn since");
    }

    #[test]
    fn the_cell_a_window_opens_on_is_seen_before_the_node_says_any_more_of_it() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let later = opened.window.seen.changed("GATE01", Some("9"));
        assert!(later, "the gate it opened on would take a turn unseen");
        let other = opened.window.seen.changed("MIRROR", Some("9"));
        assert!(!other, "the mirror, which no window has shown, was seen");
    }

    #[test]
    fn a_cell_another_window_of_the_realm_s_showed_since_is_listed_as_changed_no_more() {
        let state = State::of("seen-by-another");
        let seen = || Seen::of(Some(&state.0), Some("harbour"));
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.window.seen = seen();
        let counted = left_the_gate_for_a_turn(&mut opened);
        assert!(
            counted.ends_with("  1"),
            "the gate he left changed: {counted}"
        );
        // Another window of the realm's shows the gate at the turn it
        // has taken, which this one reads as the node next speaks.
        let turn = opened.window.order.turns.get("GATE01").cloned();
        seen().saw("GATE01", turn.as_deref());
        node_says(&mut opened, &all_turned(30));
        let counted = opened.starting("Changed  ");
        assert!(
            counted.ends_with("  0"),
            "the gate was seen there: {counted}"
        );
    }

    #[test]
    fn return_on_a_quest_goes_in_to_its_cells_and_minus_comes_out_onto_its_row() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let works = |opened: &mut Opened, cell: &str, quest: &str| {
            let changed = json!({"key": format!("cell:{cell}"), "quest": quest});
            let heard = Told::Node(Heard::Answer(json!({"changed": [changed]})));
            opened.window.hear(heard).expect("it hears");
        };
        works(&mut opened, "GATE01", "QEST-GATE");
        works(&mut opened, "MIRROR", "QEST-MIRROR");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Out a level and in to the quests: a row for each quest a
        // cell works on, the one whose cell needs him first, each
        // ending in how many cells it has.
        opened.type_in("-/que");
        let went = Instant::now();
        opened.returns(went);
        let titled = opened.starting("Quests  ");
        assert!(titled.ends_with("  2 of 2"), "two quests: {titled}");
        assert_eq!(opened.window.modes.mode, Mode::Find(String::new()));
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let first = opened.rested_on();
        assert!(
            first.starts_with("W The Mirror Builds  ") && first.ends_with("  1"),
            "the quest that needs him isn't first, or its count is off: {first}"
        );
        // What's typed narrows the quests by name, and Return goes in
        // to the one chosen: its cells and no other's, under its name.
        opened.type_in("/gat");
        opened.asked();
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.asked(), ["look GATE01"]);
        let titled = opened.starting("Gate on a Room  ");
        assert!(titled.ends_with("  1 of 1"), "one cell: {titled}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let within = opened.rested_on();
        assert!(within.ends_with("  GATE01"), "its cell: {within}");
        let rows = opened.rows();
        let other = rows[..23]
            .iter()
            .any(|row| row.contains("The Mirror Builds"));
        assert!(!other, "another quest's cell is listed: {rows:#?}");
        // - comes out onto the quest's row with what he typed there,
        // and again onto the row of the quests with what he typed
        // there, and from there no further.
        opened.type_in("-");
        assert_eq!(opened.asked(), ["look away"]);
        assert_eq!(opened.starting(">"), "> gat", "his find of the quest");
        let left = opened.rested_on();
        assert!(
            left.starts_with("Gate on a Room  ") && left.ends_with("  1"),
            "the choice isn't on the quest he came out of: {left}"
        );
        let titled = opened.starting("Quests  ");
        assert!(titled.ends_with("  1 of 2"), "one of two answers: {titled}");
        opened.type_in("-");
        assert_eq!(opened.starting(">"), "> que", "his find of the list");
        let left = opened.rested_on();
        assert!(
            left.starts_with("Quests  ") && left.ends_with("  2"),
            "the choice isn't on the list he came out of: {left}"
        );
        opened.type_in("-");
        assert_eq!(under(&opened), "nothing is further out");
        // With nothing typed over the quests, - from the second one's
        // cells comes out onto the second row, not the first.
        opened.returns(went + Duration::from_secs(4));
        opened.type_in("j");
        opened.returns(went + Duration::from_secs(6));
        // A quest is called what its cells are, as the node now says
        // them: over its cells and on its row a level out.
        let retitled = json!({"key": "cell:GATE01", "title": "π - Gate Rebuilt - core.nix"});
        let heard = Told::Node(Heard::Answer(json!({"changed": [retitled]})));
        opened.window.hear(heard).expect("it hears");
        let titled = opened.starting("Gate Rebuilt  ");
        assert!(
            titled.ends_with("  1 of 1"),
            "titled by the name it had: {titled}"
        );
        opened.type_in("-");
        let left = opened.rested_on();
        assert!(
            left.starts_with("Gate Rebuilt  "),
            "the choice isn't on the quest he came out of: {left}"
        );
        let titled = opened.starting("Quests  ");
        assert!(titled.ends_with("  2 of 2"), "both quests: {titled}");
        // A quest's cells follow the node: one that takes up another
        // quest leaves the list, which says so in its own words, and
        // out a level its quest has gone with its last cell.
        opened.type_in("k");
        opened.returns(went + Duration::from_secs(8));
        let within = opened.rested_on();
        assert!(within.ends_with("  MIRROR"), "the first quest's: {within}");
        works(&mut opened, "MIRROR", "QEST-GATE");
        let rows = opened.rows();
        let said = rows
            .iter()
            .any(|row| row.trim() == "no cell works on it now");
        assert!(said, "a cell of another quest is listed: {rows:#?}");
        opened.type_in("-");
        let titled = opened.starting("Quests  ");
        assert!(titled.ends_with("  1 of 1"), "one quest is left: {titled}");
        let both = opened.rested_on();
        assert!(
            both.starts_with("W The Mirror Builds  ") && both.ends_with("  2"),
            "the quest lacks a cell, or isn't called what its worst is: {both}"
        );
    }

    #[test]
    fn looks_lists_what_cells_point_him_at_and_return_says_what_one_points_at() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.asked();
        // The list asks the node for its sessions, and says that no
        // look has come until the node has listed them.
        runs(&mut opened, "Looks");
        assert_eq!(opened.gathers(), 1, ":Looks asked the node for none");
        let said = |opened: &Opened, words: &str| {
            let rows = opened.rows();
            rows.iter().any(|row| row.trim() == words)
        };
        let unread = "no look has come from the node";
        assert!(said(&opened, unread), "{:#?}", opened.rows());
        let pull = "https://git.example/tern/nest/pull/12";
        let wanting = |id: &str, hour: u8, look: Value| {
            json!({"key": format!("session:{id}"), "wants": {"ask": {"look": look},
                "since": format!("2026-12-08T{hour:02}:00:00Z")}})
        };
        let sessions = vec![
            wanting(
                "s2",
                9,
                json!({"title": "Mirror rebuilt", "kind": "pr", "target": pull}),
            ),
            wanting(
                "s9",
                11,
                json!({"title": "The plan", "kind": "file",
                "target": "/work/plan.md", "text": "# The plan\n\nfirst the mirror\n"}),
            ),
            json!({"key": "session:s1", "wants": {"since": "2026-12-08T11:30:00Z",
                "said": "Which rooms?", "asked": "Which rooms?"}}),
        ];
        let heard = Told::Reach(Answered::Lines(Some(sessions)));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(opened.gathers(), 0, "an answer was asked for again");
        // The newest is first, each a row of its title, and under
        // the list the cell that wants it, by its name where the
        // node holds its cell; a want that points at nothing is no
        // row.
        let titled = opened.starting("Looks  ");
        assert!(titled.ends_with("  2 of 2"), "two looks: {titled}");
        let first = opened.rested_on();
        assert!(
            first.contains(" The plan  ") && !first.contains("s9") && said(&opened, "s9"),
            "the newest isn't first, or isn't said its session's under the list: {first}"
        );
        assert!(said(&opened, "first the mirror"), "its words aren't shown");
        opened.type_in("j");
        let second = opened.rested_on();
        assert!(
            second.contains(" Mirror rebuilt  ") && said(&opened, "The Mirror Builds"),
            "the older isn't second, or isn't said its cell's under the list: {second}"
        );
        // Return on a look where the portal runs on no desk opens
        // nothing and asks the node nothing: the line says the
        // address it points at, and the list stays.
        let went = Instant::now();
        opened.returns(went);
        assert_eq!(opened.asked(), [""; 0], "Return on a look asked the node");
        assert_eq!(opened.browsed.try_iter().count(), 0, "a page was opened");
        assert_eq!(under(&opened).trim(), pull);
        // On a desk the page is handed to its opener, once, and the
        // line says so; the list stays, for the next.
        opened.window.opener = Some("opens-it");
        opened.returns(went + Duration::from_secs(2));
        let sent: Vec<Open> = opened.browsed.try_iter().collect();
        let asked = Open {
            with: "opens-it",
            target: pull.to_owned(),
            whole: None,
        };
        assert_eq!(sent, [asked]);
        assert_eq!(under(&opened).trim(), format!("opening {pull}"));
        assert_eq!(opened.asked(), [""; 0], "opening a page asked the node");
        // An opener that fails is said, with the address after it,
        // and one that went well leaves the line as it was.
        let ended = |went| {
            let target = pull.to_owned();
            Told::Opened(Pointed::Page(opener::Opened { target, went }))
        };
        opened.window.hear(ended(Ok(()))).expect("it hears");
        assert_eq!(under(&opened).trim(), format!("opening {pull}"));
        let failed = Err("opens-it ended with 3".to_owned());
        opened.window.hear(ended(failed)).expect("it hears");
        let said = under(&opened);
        assert!(
            said.trim()
                .starts_with("couldn't open it: opens-it ended with 3"),
            "{said}"
        );
        assert!(said.contains(pull), "the address isn't said: {said}");
        // A file's words aren't a page: nothing is handed over.
        opened.type_in("k");
        opened.returns(went + Duration::from_secs(4));
        assert_eq!(opened.browsed.try_iter().count(), 0, "a file was opened");
        assert!(
            under(&opened)
                .trim()
                .starts_with("nothing opens a file's words"),
            "{}",
            under(&opened)
        );
        opened.type_in("j");
        let titled = opened.starting("Looks  ");
        assert!(titled.ends_with("  2 of 2"), "the list went: {titled}");
        // A level out names the list with how many it holds.
        opened.type_in("-");
        let counted = opened.starting("Looks  ");
        assert!(counted.ends_with("  2"), "two looks: {counted}");
    }

    #[test]
    fn return_on_a_look_nothing_here_opens_shows_the_cell_that_points_at_it() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // Each says its look in its presence: a session's own screen,
        // by a session whose cell the node holds, and a diff on its
        // machine, by one the node holds no cell for.
        let stands = |by: &str, hour: u8, kind: &str, title: &str| {
            let at = format!("2026-12-08T{hour:02}:00:00Z");
            let look = json!({"id": format!("of-{by}"), "at": at, "title": title,
                "kind": kind, "target": by, "state": "waiting"});
            json!({"key": format!("session:{by}"), "presence": {"looks": [look]}})
        };
        let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
        let sessions = vec![
            stands("s2", 11, "terminal", "Its window"),
            stands("s9", 9, "diff", "What changed"),
        ];
        let heard = Told::Reach(Answered::Lines(Some(sessions)));
        opened.window.hear(heard).expect("it hears");
        opened.asked();
        // With no cell to go to, the line says where it is to be
        // read, the node is asked nothing and the list stays.
        opened.type_in("j");
        let rested = opened.rested_on();
        assert!(
            rested.contains(" What changed  "),
            "not the older: {rested}"
        );
        let went = Instant::now();
        opened.returns(went);
        assert_eq!(
            opened.asked(),
            [""; 0],
            "a look with no cell asked the node"
        );
        let said = under(&opened);
        assert!(said.trim().starts_with("nothing to open here"), "{said}");
        assert_eq!(told(&opened), [], "told he saw what he was shown none of");
        let titled = opened.starting("Looks  ");
        assert!(titled.ends_with("  2 of 2"), "the list went: {titled}");
        // A session's own screen is read on its cell: Return asks
        // the node how that cell is joined, as on a row of a list of
        // cells, on a desk as off one, and no opener is handed it.
        opened.window.opener = Some("opens-it");
        opened.type_in("k");
        let rested = opened.rested_on();
        assert!(rested.contains(" Its window  "), "not the newer: {rested}");
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.asked(), ["join MIRROR"]);
        assert_eq!(
            opened.browsed.try_iter().count(),
            0,
            "an opener was handed it"
        );
        let said = under(&opened);
        assert!(said.contains("opening The Mirror Builds"), "{said}");
        // Shown its cell, he has gone where the look sent him: its
        // session is told he saw it, as his launcher's Return tells
        // one, so a look he went to isn't one he goes to again.
        let answer = answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Look("of-s2".to_owned()),
            raised: None,
            picked: None,
        };
        let by = "The Mirror Builds".to_owned();
        assert_eq!(told(&opened), [Tell { answer, by }], "its session, once");
    }

    #[test]
    fn a_file_a_session_on_this_machine_points_at_is_opened_by_the_desk_s_opener() {
        let state = State::of("a-file-look-here");
        std::fs::create_dir_all(&state.0).expect("a folder is made");
        let plan = state.0.join("plan.md");
        std::fs::write(&plan, "# The plan\n").expect("a file is written");
        let plan = plan.to_str().expect("a path in letters").to_owned();
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // A session says its looks in its presence alone at home,
        // each a file by its path, and the node says whether the
        // session runs on this machine.
        let saying = |id: &str, here: bool, minute: u8| {
            let look = json!({"id": format!("L{minute}"), "title": "The plan",
                "kind": "file", "target": plan, "state": "waiting", "asks": true,
                "raised": 3, "at": format!("2026-12-08T11:{minute:02}:00Z")});
            json!({"key": format!("session:{id}"), "here": here,
                "presence": {"looks": [look]}})
        };
        let sessions = vec![saying("s2", true, 30), saying("s9", false, 10)];
        let heard = Told::Reach(Answered::Lines(Some(sessions)));
        opened.window.hear(heard).expect("it hears");
        opened.asked();
        let first = opened.rested_on();
        let rows = opened.rows();
        let names = rows.iter().any(|row| row.trim() == "The Mirror Builds");
        assert!(first.contains(" The plan  ") && names, "{first}: {rows:#?}");
        // Through ssh, or on no desk, the line says its path.
        let went = Instant::now() + Duration::from_secs(2);
        opened.returns(went);
        assert_eq!(opened.browsed.try_iter().count(), 0, "a file was opened");
        // A path longer than the row is cut in its middle.
        let said = under(&opened);
        let whole = said.trim().starts_with('/') && said.trim().ends_with("/plan.md");
        assert!(whole, "the line doesn't say its path: {said}");
        // On a desk it is handed to the opener by its path, once,
        // and nothing is asked of the node. Once it has opened, its
        // session is told he saw it, by the look's id and raising:
        // no want stands behind a look only a presence says.
        opened.window.opener = Some("opens-it");
        opened.returns(went + Duration::from_secs(2));
        let sent: Vec<Open> = opened.browsed.try_iter().collect();
        let (with, target, whole) = ("opens-it", plan.clone(), None);
        let asked = Open {
            with,
            target,
            whole,
        };
        assert_eq!(sent, [asked]);
        assert_eq!(under(&opened).trim(), "opening plan.md");
        let target = plan.clone();
        let ended = Pointed::Page(opener::Opened {
            target,
            went: Ok(()),
        });
        assert_eq!(
            opened.lowered.try_iter().count(),
            0,
            "told before it opened"
        );
        opened.window.hear(Told::Opened(ended)).expect("it hears");
        let answer = answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Look("L30".to_owned()),
            raised: Some(3),
            picked: None,
        };
        let by = "The Mirror Builds".to_owned();
        let told: Vec<Tell> = opened.lowered.try_iter().collect();
        assert_eq!(told, [Tell { answer, by }], "its session wasn't told");
        assert_eq!(opened.asked(), [""; 0], "opening a file asked the node");
        // The same file of a session on another machine is none of
        // this machine's: nothing is handed over.
        opened.type_in("j");
        opened.returns(went + Duration::from_secs(4));
        assert_eq!(
            opened.browsed.try_iter().count(),
            0,
            "a file elsewhere opened"
        );
        let said = under(&opened);
        assert!(said.trim().starts_with("nothing to open here"), "{said}");
    }

    #[test]
    fn dd_on_a_look_tells_its_session_he_saw_it_with_nothing_opened_and_nothing_asked() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // Three looks said in presences alone, newest first: one
        // that asks only to be seen, one that offers him a choice,
        // and one of a session the node holds no cell for.
        let saying = |id: &str, minute: u8, choices: Value| {
            let asks = choices != json!([]);
            let look = json!({"id": format!("L{minute}"), "title": "The plan",
                "kind": "page", "target": "https://git.example/plan", "state": "waiting",
                "asks": asks, "choices": choices, "raised": 3,
                "at": format!("2026-12-08T11:{minute:02}:00Z")});
            json!({"key": format!("session:{id}"), "presence": {"looks": [look]}})
        };
        let picks = json!([{"value": "keep"}, {"value": "drop"}]);
        let sessions = vec![
            saying("s2", 30, json!([])),
            saying("s1", 20, picks),
            saying("s9", 10, json!([])),
        ];
        let heard = Told::Reach(Answered::Lines(Some(sessions)));
        opened.window.hear(heard).expect("it hears");
        opened.asked();
        opened.window.opener = Some("opens-it");
        // His launcher's Clear: the session is told by the look's id
        // and raising at once, and the line says so.
        opened.type_in("dd");
        let mirror = || Tell {
            answer: answer::Answer {
                address: "MIRROR".to_owned(),
                names: answer::Names::Look("L30".to_owned()),
                raised: Some(3),
                picked: None,
            },
            by: "The Mirror Builds".to_owned(),
        };
        let told: Vec<Tell> = opened.lowered.try_iter().collect();
        assert_eq!(told, [mirror()], "its session wasn't told");
        assert_eq!(under(&opened), "telling The Mirror Builds you saw it");
        // One that wants more than to be seen stays, and so does
        // one whose session the node holds no cell for.
        opened.type_in("jdd");
        let wants = "it wants an answer of yours: Return lists them";
        assert_eq!(under(&opened), wants);
        opened.type_in("jdd");
        assert_eq!(under(&opened), "nothing here can tell s9 you saw it");
        let told = opened.lowered.try_iter().count();
        assert_eq!(told, 0, "a look that stays was answered");
        // A count takes that many rows: those that ask only to be
        // seen are told, and how many stay is said.
        opened.type_in("gg3dd");
        let told: Vec<Tell> = opened.lowered.try_iter().collect();
        assert_eq!(told, [mirror()], "one of three asks only to be seen");
        let several = "telling 1 of 3 looks' sessions you saw them \u{b7} 2 left listed";
        assert_eq!(under(&opened), several);
        opened.type_in("j2dd");
        let none = "no look among these rows asks only to be seen";
        assert_eq!(under(&opened), none);
        // Nothing was opened, the node was asked nothing, and the
        // line asked nothing: Return still opens the chosen look.
        let opens = opened.browsed.try_iter().count();
        assert_eq!(opens, 0, "a cleared look was opened");
        assert_eq!(opened.asked(), [""; 0], "clearing a look asked the node");
        opened.type_in("gg");
        opened.returns(Instant::now() + Duration::from_secs(2));
        let opens = opened.browsed.try_iter().count();
        assert_eq!(opens, 1, "Return answered an ask no look made");
    }

    #[test]
    fn return_on_a_look_that_offers_choices_lists_them_and_a_pick_tells_its_session() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // One look a presence says, as it is raised the `raised`th
        // time, and another under it that asks only to be seen.
        let listing = |raised: u64, choices: Value| {
            let look = |id: &str, minute: u8, asks: Value| {
                json!({"id": id, "title": format!("The plan {id}"), "kind": "page",
                "target": "https://tern.example/plan", "state": "waiting",
                "asks": asks != json!([]), "choices": asks, "raised": raised,
                "at": format!("2026-12-08T11:{minute:02}:00Z")})
            };
            let looks = [look("L30", 30, choices), look("L20", 20, json!([]))];
            let session = json!({"key": "session:s2", "presence": {"looks": looks}});
            Told::Reach(Answered::Lines(Some(vec![session])))
        };
        let picks = json!([{"label": "Keep It"}, {"label": "Roll It Back"}]);
        let heard = listing(3, picks.clone());
        opened.window.hear(heard).expect("it hears");
        opened.window.opener = Some("opens-it");
        let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
        let pick = |raised: u64, label: &str| Tell {
            answer: answer::Answer {
                address: "MIRROR".to_owned(),
                names: answer::Names::Look("L30".to_owned()),
                raised: Some(raised),
                picked: Some(Box::new(answer::Pick {
                    value: label.to_owned(),
                    label: label.to_owned(),
                })),
            },
            by: "The Mirror Builds".to_owned(),
        };
        // Return goes a level in: the float is titled by the look,
        // its first row opens it and its choices stand under that,
        // so a Return pressed twice tells nobody a thing.
        let went = Instant::now() + Duration::from_secs(2);
        opened.returns(went);
        let titled = opened.starting("The plan L30");
        assert!(titled.ends_with("  3 of 3"), "titled by the look: {titled}");
        assert_eq!(opened.rested_on(), "Open it");
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.browsed.try_iter().count(), 1, "it wasn't opened");
        assert_eq!(told(&opened), [], "opening it answered it");
        // A choice is told to its session by the look's id and the
        // raising he read, and he is back in the list of looks, on
        // its row.
        opened.type_in("jj");
        assert_eq!(opened.rested_on(), "Roll It Back");
        opened.returns(went + Duration::from_secs(4));
        assert_eq!(told(&opened), [pick(3, "Roll It Back")]);
        let telling = "telling The Mirror Builds you picked \"Roll It Back\"";
        assert_eq!(under(&opened), telling);
        let rests = |opened: &Opened| opened.rested_on().contains("The plan L30");
        assert!(rests(&opened), "left its row: {}", opened.rested_on());
        let lowered = |went| {
            let by = "The Mirror Builds".to_owned();
            let picked = Some("Roll It Back".to_owned());
            Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
        };
        opened.window.hear(lowered(Ok(()))).expect("it hears");
        let is_told = "The Mirror Builds is told you picked \"Roll It Back\"";
        notes(&opened, &[is_told]);
        let refused = Err("MIRROR asks something else now".to_owned());
        opened.window.hear(lowered(refused)).expect("it hears");
        let unsaid = "couldn't tell The Mirror Builds you picked \"Roll It Back\": \
                      MIRROR asks something else now";
        notes(&opened, &[unsaid]);
        // `-` goes out with nothing sent.
        opened.returns(went + Duration::from_secs(6));
        opened.type_in("j-");
        assert!(rests(&opened), "left its row: {}", opened.rested_on());
        assert_eq!(told(&opened), [], "going out answered it");
        // A look raised again while he reads its answers, or one
        // that has gone, is another: nothing is sent, and it says so.
        opened.returns(went + Duration::from_secs(8));
        opened.window.hear(listing(4, picks)).expect("it hears");
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "Keep It");
        opened.returns(went + Duration::from_secs(10));
        let another = "The Mirror Builds asks something else now: nothing was sent";
        assert_eq!(under(&opened), another);
        opened.returns(went + Duration::from_secs(12));
        opened.window.hear(listing(4, json!([]))).expect("it hears");
        opened.type_in("j");
        opened.returns(went + Duration::from_secs(14));
        assert_eq!(under(&opened), another, "it offers no choice now");
        assert_eq!(told(&opened), [], "a look he didn't read was answered");
    }

    #[test]
    fn shift_and_an_arrow_page_a_look_s_side_and_it_is_at_its_top_wherever_he_goes() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // A look that says thirty lines, each a word too long to
        // share a row, over one that says none.
        let word = |nth: usize| format!("word-{nth:02}-{}", "x".repeat(32));
        let happened = (1..=30).map(word).collect::<Vec<String>>().join(" ");
        let look = |id: &str, minute: u8, more: Value| {
            let mut look = json!({"id": id, "title": format!("The plan {id}"),
                "kind": "page", "target": "https://tern.example/plan", "state": "waiting",
                "raised": 3, "at": format!("2026-12-08T11:{minute:02}:00Z")});
            for (field, said) in more.as_object().expect("fields") {
                look[field] = said.clone();
            }
            look
        };
        let wordy = json!({"happened": happened, "asks": true,
            "choices": [{"label": "Keep It"}]});
        let other = [look("L25", 25, wordy.clone()), look("L20", 20, json!({}))];
        let looks = [look("L30", 30, wordy), look("L20", 20, json!({}))];
        let session = json!({"key": "session:s2", "presence": {"looks": looks}});
        let listing = || Told::Reach(Answered::Lines(Some(vec![session.clone()])));
        opened.window.hear(listing()).expect("it hears");
        let counted = |opened: &Opened, of: &str| {
            let rows = floated(opened);
            rows.iter().find(|row| row.ends_with(of)).cloned()
        };
        let above = |opened: &Opened| counted(opened, "lines above");
        let more = |opened: &Opened| counted(opened, "more lines");
        let shows = |opened: &Opened, nth: usize| floated(opened).contains(&word(nth));
        let (on, back) = (KeyCode::Down, KeyCode::Up);
        // Forty lines in the fifteen rows its side has under the
        // list: fourteen shown, and the rest counted.
        assert_eq!(above(&opened), None, "it began paged");
        assert_eq!(more(&opened).as_deref(), Some("26 more lines"));
        assert!(shows(&opened, 11) && !shows(&opened, 12), "its rows moved");
        // Shift+Down begins at the first line not yet shown, the
        // choice where it was, and says how many are above.
        opened.press(on, KeyModifiers::SHIFT);
        assert!(
            opened.rested_on().contains("The plan L30"),
            "the choice moved"
        );
        assert_eq!(above(&opened).as_deref(), Some("14 lines above"));
        assert_eq!(more(&opened).as_deref(), Some("13 more lines"));
        assert!(
            shows(&opened, 12) && !shows(&opened, 11),
            "a line was skipped"
        );
        // The last page ends on its last line, however many more
        // times the key is pressed, and Shift+Up goes back a page.
        for _ in 0..9 {
            opened.press(on, KeyModifiers::SHIFT);
        }
        assert_eq!(more(&opened), None, "it passed its end");
        assert_eq!(above(&opened).as_deref(), Some("26 lines above"));
        let points = "https://tern.example/plan".to_owned();
        assert!(
            floated(&opened).contains(&points),
            "its last line isn't shown"
        );
        assert!(
            shows(&opened, 30),
            "a line under the last page's first is gone"
        );
        opened.press(back, KeyModifiers::SHIFT);
        assert!(
            more(&opened).is_some() && above(&opened).is_some(),
            "a page back from the last didn't count lines above and under"
        );
        // The node listing the looks again leaves it where he reads.
        let paged = above(&opened);
        opened.window.hear(listing()).expect("it hears");
        assert_eq!(above(&opened), paged, "a listing moved what he reads");
        // The look he leaves and comes back to is at its top, no
        // other key pressed between.
        opened.type_in("jk");
        assert!(opened.rested_on().contains("The plan L30"), "left its row");
        assert_eq!(above(&opened), None, "it kept a page he left");
        // On a look that says no more than its side holds the keys
        // do nothing and say nothing.
        opened.type_in("j");
        opened.press(on, KeyModifiers::SHIFT);
        assert_eq!((above(&opened), more(&opened)), (None, None));
        assert_eq!(under(&opened), "", "it said something");
        opened.type_in("k");
        // A level in is at its top, paged there too, and so is the
        // list he comes out to.
        opened.press(on, KeyModifiers::SHIFT);
        let went = Instant::now() + Duration::from_secs(2);
        opened.returns(went);
        assert_eq!(opened.rested_on(), "Open it");
        assert_eq!(above(&opened), None, "a level in began paged");
        opened.press(on, KeyModifiers::SHIFT);
        assert!(above(&opened).is_some(), "a level in has no pages");
        opened.type_in("-");
        assert!(opened.rested_on().contains("The plan L30"), "left its row");
        assert_eq!(above(&opened), None, "going out kept a page");
        // A window of another size begins it at its top: the row it
        // was paged to would begin no page there.
        opened.press(on, KeyModifiers::SHIFT);
        assert!(above(&opened).is_some(), "it has no pages");
        let sized = Told::Terminal(Event::Resize(80, 29), Instant::now());
        opened.window.hear(sized).expect("it hears");
        assert_eq!(above(&opened), None, "a new size kept the page");
        assert!(more(&opened).is_some(), "its lines went");
        // A look the list comes to by itself, the one he paged gone
        // from it, is at its top as well: the page was that look's.
        opened.press(on, KeyModifiers::SHIFT);
        assert!(above(&opened).is_some(), "it has no pages");
        let session = json!({"key": "session:s2", "presence": {"looks": other}});
        let relisted = Told::Reach(Answered::Lines(Some(vec![session])));
        opened.window.hear(relisted).expect("it hears");
        assert!(opened.rested_on().contains("The plan L25"), "chose no look");
        assert_eq!(above(&opened), None, "another look took the page");
        assert!(more(&opened).is_some(), "its lines went");
    }

    #[test]
    fn a_file_on_another_machine_is_copied_here_where_its_look_names_a_copy() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // A room's session says where a copy of its file lies in its
        // quest's folder, which the node's share brings to every
        // machine the quest is on, and the sum of its bytes.
        let sum = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
        let far = "/work/quests/U30BT9/attachments/as-said.md";
        let copy = json!({"quest": "U30BT9", "path": "attachments/plan.md", "sha256": sum});
        let look = json!({"id": "L30", "title": "The plan", "kind": "file", "target": far,
            "state": "waiting", "raised": 3, "at": "2026-12-08T11:30:00Z", "copy": copy});
        let session = json!({"key": "session:s2", "here": false,
            "presence": {"looks": [look]}});
        let heard = Told::Reach(Answered::Lines(Some(vec![session])));
        opened.window.hear(heard).expect("it hears");
        opened.asked();
        // On a desk the opener's thread is handed what the look
        // names, by its path there and the three parts of its copy.
        let went = Instant::now() + Duration::from_secs(2);
        opened.window.opener = Some("opens-it");
        opened.returns(went);
        let sent: Vec<Open> = opened.browsed.try_iter().collect();
        let whole = Some(crate::looks::Whole {
            quest: "U30BT9".to_owned(),
            path: "attachments/plan.md".to_owned(),
            sum: sum.to_owned(),
        });
        let asked = Open {
            with: "opens-it",
            target: far.to_owned(),
            whole,
        };
        assert_eq!(sent, [asked]);
        // What opens is the copy, so the line calls it by its name.
        assert_eq!(under(&opened).trim(), "opening plan.md");
        // A copy that couldn't be made is said with why, and its
        // session is told nothing: he hasn't seen it.
        let unmade = Err("it isn't in the quest's folder here yet".to_owned());
        let target = far.to_owned();
        let ended = Pointed::Page(opener::Opened {
            target,
            went: unmade,
        });
        opened.window.hear(Told::Opened(ended)).expect("it hears");
        let said = under(&opened);
        let why = "couldn't open it: it isn't in the quest's folder here yet";
        assert!(said.trim().starts_with(why), "{said}");
        assert_eq!(opened.lowered.try_iter().count(), 0, "told he saw it");
        assert_eq!(opened.asked(), [""; 0], "a copy asked the node");
        // On no desk nothing copies it: Return shows the cell of
        // the session that names it, where the file is read.
        opened.window.opener = None;
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.browsed.try_iter().count(), 0, "a copy was asked for");
        assert_eq!(opened.asked(), ["join MIRROR"]);
    }

    #[test]
    fn a_look_that_asks_only_to_be_seen_is_answered_once_its_page_has_opened() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Looks");
        // The mirror's look asks only to be seen, and is the newer;
        // the gate's offers him a choice.
        let (page, pull) = (
            "https://tern.example/plan",
            "https://git.example/t/n/pull/12",
        );
        let wanting = |id: &str, hour: u8, target: &str, choices: Value| {
            let look = json!({"title": "A look", "target": target});
            json!({"key": format!("session:{id}"), "wants": {"kind": "look",
                "since": format!("2026-12-08T{hour:02}:00:00Z"),
                "ask": {"look": look, "choices": choices, "raised": 2}}})
        };
        let sessions = vec![
            wanting("s2", 11, page, json!([{"value": "seen"}])),
            wanting("s1", 9, pull, json!([{"value": "keep"}, {"value": "drop"}])),
        ];
        let heard = Told::Reach(Answered::Lines(Some(sessions)));
        opened.window.hear(heard).expect("it hears");
        opened.window.opener = Some("opens-it");
        let ended = |target: &str, went| {
            let target = target.to_owned();
            Told::Opened(Pointed::Page(opener::Opened { target, went }))
        };
        let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
        // Nothing is told while the opener runs, nor where it fails:
        // he saw nothing, and the look stays his. Each Return is a
        // press of its own, well after the one that ran the command.
        let went = Instant::now() + Duration::from_secs(2);
        opened.returns(went);
        assert_eq!(
            opened.browsed.try_iter().count(),
            1,
            "the page wasn't opened"
        );
        let failed = Err("opens-it ended with 3".to_owned());
        opened.window.hear(ended(page, failed)).expect("it hears");
        assert_eq!(told(&opened), [], "told of a page that didn't open");
        // Once its page has opened its session is told he saw it,
        // once, as the want the session named and by its cell.
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(told(&opened), [], "told before the page opened");
        opened.window.hear(ended(page, Ok(()))).expect("it hears");
        let answer = answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
            raised: Some(2),
            picked: None,
        };
        let by = "The Mirror Builds".to_owned();
        assert_eq!(told(&opened), [Tell { answer, by }]);
        opened.window.hear(ended(page, Ok(()))).expect("it hears");
        assert_eq!(told(&opened), [], "told twice of one opening");
        // How telling it went is said by the cell's name.
        let lowered = |went| {
            let (by, picked) = ("The Mirror Builds".to_owned(), None);
            Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
        };
        // Told, the list is asked for again, so the row leaves once
        // the node no longer says it; refused, it stands as it was.
        let _ = opened.gathers();
        opened.window.hear(lowered(Ok(()))).expect("it hears");
        notes(&opened, &["The Mirror Builds is told you saw it"]);
        assert_eq!(opened.gathers(), 1, "the list wasn't asked for again");
        let refused = Err("MIRROR asks something else now".to_owned());
        opened.window.hear(lowered(refused)).expect("it hears");
        assert_eq!(
            opened.gathers(),
            0,
            "a look not told of was asked for again"
        );
        let unsaid = "couldn't tell The Mirror Builds you saw it: MIRROR asks something else now";
        notes(&opened, &[unsaid]);
        // A look that offers him a choice waits for it, opened or
        // not: Return lists its answers, and on the first row of
        // those opens it as it did.
        opened.type_in("j");
        opened.returns(went + Duration::from_secs(4));
        opened.returns(went + Duration::from_secs(5));
        opened.window.hear(ended(pull, Ok(()))).expect("it hears");
        assert_eq!(
            opened.browsed.try_iter().count(),
            2,
            "its page wasn't opened"
        );
        assert_eq!(told(&opened), [], "a look with choices was answered");
        // Two presses of one row are two openings, each answered by
        // its own end: the first's failing tells nothing, though the
        // second's page has yet to open, and the second's is told.
        opened.type_in("-k");
        opened.returns(went + Duration::from_secs(6));
        opened.returns(went + Duration::from_secs(8));
        let failed = Err("opens-it ended with 3".to_owned());
        opened.window.hear(ended(page, failed)).expect("it hears");
        assert_eq!(told(&opened), [], "one opening's end told of another's");
        opened.window.hear(ended(page, Ok(()))).expect("it hears");
        assert_eq!(
            told(&opened).len(),
            1,
            "the page that opened wasn't told of"
        );
        // And where nothing here opens a page, nothing is told.
        opened.window.opener = None;
        opened.returns(went + Duration::from_secs(10));
        opened.window.hear(ended(page, Ok(()))).expect("it hears");
        assert_eq!(told(&opened), [], "told of a page only said");
    }

    /// Hears the node list its two cells' sessions with the lines
    /// each keeps, the mirror's now saying `mirror`.
    fn node_lists(opened: &mut Opened, mirror: &str) {
        let said = |text: &str| json!({"text": text});
        let gate = json!({"landed": said("The hourly build is green"),
            "now": said("Reading the room's log")});
        let sessions = vec![
            json!({"key": "session:s1", "presence": {"strip": gate}}),
            json!({"key": "session:s2", "presence": {"strip": {"now": said(mirror)}}}),
        ];
        let heard = Told::Reach(Answered::Lines(Some(sessions)));
        opened.window.hear(heard).expect("it hears");
    }

    #[test]
    fn a_word_is_searched_across_what_every_cell_says_and_read_under_each_cell() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        // The list of every cell reads no lines, however the node's
        // cells change under it.
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        node_says(&mut opened, &[]);
        assert_eq!(opened.gathers(), 0, "a list of cells asked for lines");
        // A level out counts the search's rows, so asks; and what
        // the node answers is counted without asking again.
        opened.type_in("-");
        assert_eq!(opened.gathers(), 1, "going out a level");
        let unread = opened.starting("Search  ");
        assert!(unread.ends_with("  0"), "lines not read yet: {unread}");
        node_lists(&mut opened, "Mirroring the rooms");
        assert_eq!(opened.gathers(), 0, "an answer was asked for again");
        let counted = opened.starting("Search  ");
        assert!(
            counted.ends_with("  5"),
            "two cells, three lines: {counted}"
        );
        opened.type_in("/search");
        let went = Instant::now();
        opened.returns(went);
        assert_eq!(opened.gathers(), 1, "going in to the search");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  5 of 5"), "every row: {titled}");
        // A level out and in again keeps what the node listed.
        opened.type_in("-");
        let kept = opened.rested_on();
        assert!(
            kept.starts_with("Search  ") && kept.ends_with("  5"),
            "the lines went with the level: {kept}"
        );
        opened.returns(went + Duration::from_secs(1));
        assert_eq!(opened.gathers(), 2, "out a level and in again");
        // Each cell in the order the list of every cell has them,
        // and under each what it says.
        let rows = opened.rows();
        let first = rows
            .iter()
            .position(|row| row.contains("W The Mirror Builds"));
        let first = first.expect("the cell that needs him is listed");
        let under: Vec<&str> = rows[first + 1..first + 5]
            .iter()
            .map(|row| row.trim())
            .collect();
        assert_eq!(under[0], "now       Mirroring the rooms");
        assert!(under[1].contains("Gate on a Room"), "{under:#?}");
        assert_eq!(under[2], "landed    The hourly build is green");
        assert_eq!(under[3], "now       Reading the room's log");
        // A word typed keeps the lines that hold it, each under its
        // cell, and j goes down to the line.
        opened.type_in("/rooms");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  2 of 5"), "one cell says it: {titled}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.asked();
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "now       Mirroring the rooms");
        // The line is its cell's, whose session stays watched.
        assert_eq!(opened.asked(), [""; 0], "a line looked away from its cell");
        // The node's cells changing under the search asks again, and
        // what it then lists is found over, the choice on its line; a
        // node that doesn't say leaves what it last said.
        node_says(&mut opened, &[]);
        assert_eq!(opened.gathers(), 1, "the node's cells changed");
        node_lists(&mut opened, "Mirrors the rooms");
        assert_eq!(opened.rested_on(), "now       Mirrors the rooms");
        let silent = Told::Reach(Answered::Lines(None));
        opened.window.hear(silent).expect("it hears");
        assert_eq!(opened.rested_on(), "now       Mirrors the rooms");
        assert_eq!(opened.gathers(), 0, "an answer asked again");
        // Return on a line opens the cell that says it.
        opened.asked();
        opened.returns(went + Duration::from_secs(2));
        let asked = opened.asked();
        assert_eq!(asked.last().map(String::as_str), Some("join MIRROR"));
    }

    #[test]
    fn a_word_is_searched_in_what_the_cells_wrote_once_their_logs_are_read() {
        use crate::wrote::{Folder, add, replied, typed};
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        // The list of every cell reads no log; a level out counts the
        // search's rows, so has both cells' sessions read.
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(opened.recalls(), [""; 0], "a list of cells read logs");
        opened.type_in("-");
        assert_eq!(opened.recalls(), ["s1 s2"], "going out a level");
        let folder = Folder::of("window");
        let said = [
            typed("e1", "Cut the keys for the rooms"),
            replied("e2", "The keys are cut.\nNothing else changed."),
        ];
        let log = folder.log("--src--/2026-12-09T10-00-00-000Z_s2.jsonl", None, &said);
        let read = |opened: &mut Opened| {
            let heard = Told::Reach(Answered::Wrote(folder.read(&["s1", "s2"])));
            opened.window.hear(heard).expect("it hears");
        };
        // What was written is no row until the node has listed what
        // the cells say, which the list says is unread till then.
        read(&mut opened);
        let unread = opened.starting("Search  ");
        assert!(unread.ends_with("  0"), "lines not read yet: {unread}");
        node_lists(&mut opened, "Mirroring the rooms");
        let counted = opened.starting("Search  ");
        assert!(
            counted.ends_with("  8"),
            "five rows, three lines: {counted}"
        );
        opened.type_in("/search");
        let went = Instant::now();
        opened.returns(went);
        assert_eq!(opened.recalls(), ["s1 s2"], "going in to the search");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  5 of 8"), "nothing typed: {titled}");
        // A session two cells name is read for neither, and what was
        // read of it while one did is no row meanwhile.
        node_says(&mut opened, &[json!({"key": "cell:GATE01", "id": "s2"})]);
        assert_eq!(opened.recalls(), [""], "two cells name one session");
        let titled = opened.starting("Search  ");
        // The node listed what that cell says by the session it named.
        assert!(titled.ends_with("  4 of 4"), "what neither wrote: {titled}");
        opened.type_in("/keys");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  0 of 4"), "a word it wrote: {titled}");
        for _ in "keys".chars() {
            opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        }
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        node_says(&mut opened, &[json!({"key": "cell:GATE01", "id": "s1"})]);
        assert_eq!(opened.recalls(), ["s1 s2"], "each names its own again");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  5 of 8"), "what one wrote: {titled}");
        // A word typed finds the lines that hold it under their cell,
        // the newest first, after what the cell says.
        opened.type_in("/KEYS");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  3 of 8"), "a cell, two lines: {titled}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert!(opened.rested_on().contains("The Mirror Builds"), "its cell");
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "wrote     The keys are cut.");
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "you typed Cut the keys for the rooms");
        // A log read again while the list floats is found over, the
        // choice on its row; and the node's cells changing under the
        // list has the logs read again.
        add(&log, &[replied("e3", "New keys went to the rooms.")]);
        read(&mut opened);
        assert_eq!(opened.rested_on(), "you typed Cut the keys for the rooms");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  4 of 9"), "one line more: {titled}");
        opened.type_in("kk");
        assert_eq!(opened.rested_on(), "wrote     New keys went to the rooms.");
        node_says(&mut opened, &[]);
        assert_eq!(opened.recalls(), ["s1 s2"], "the node's cells changed");
        // Return on a line opens the cell that wrote it.
        opened.asked();
        opened.returns(went + Duration::from_secs(2));
        let asked = opened.asked();
        assert_eq!(asked.last().map(String::as_str), Some("join MIRROR"));
    }

    /// An ask of the node as its words and then its sessions.
    fn afar(ask: &far::Ask) -> String {
        let ids: Vec<&str> = ask
            .sessions
            .iter()
            .map(|sought| sought.id.as_str())
            .collect();
        format!("{}: {}", ask.words.join(" "), ids.join(" "))
    }

    /// Hears the node answer `ask` with two lines the mirror wrote
    /// and three older ones counted.
    fn node_recalls(opened: &mut Opened, ask: &far::Ask) {
        let line = |entry: &str, who: &str, text: &str| {
            json!({"entry": entry, "nth": 0, "who": who,
                "text": text})
        };
        let lines = [
            line("e2", "model", "The keys are cut."),
            line("e1", "person", "Cut the keys for the rooms"),
        ];
        let answer = json!({"recalled": [{"id": "s2", "older": 3, "lines": lines}]});
        let told = far::answering(ask, &answer);
        let heard = Told::Reach(Answered::Far(ask.clone(), told));
        opened.window.hear(heard).expect("it hears");
    }

    #[test]
    fn a_word_is_searched_in_what_a_cell_with_no_log_here_wrote_as_the_node_answers() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        let unlogged = |opened: &mut Opened, sessions: &[&str]| {
            let sessions = sessions.iter().map(|id| (*id).to_owned()).collect();
            let heard = Told::Reach(Answered::Unlogged(sessions));
            opened.window.hear(heard).expect("it hears");
        };
        // The list of every cell looks a word up in what none wrote.
        unlogged(&mut opened, &["s2"]);
        opened.finds();
        opened.type_in("keys");
        let asked = opened.asks_afar();
        assert!(
            asked.is_empty(),
            "a list of cells asked the node: {asked:?}"
        );
        for _ in "keys".chars() {
            opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        }
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/search");
        opened.returns(Instant::now());
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        node_lists(&mut opened, "Mirroring the rooms");
        let asked = opened.asks_afar();
        assert!(asked.is_empty(), "nothing is typed to ask for: {asked:?}");
        // Each letter typed is another ask of the cell with no log
        // here alone, which the thread asks once he stops.
        opened.type_in("/key");
        let asks = opened.asks_afar();
        let said: Vec<String> = asks.iter().map(afar).collect();
        assert_eq!(said, ["k: s2", "ke: s2", "key: s2"], "as he typed");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  0 of 5"), "not answered yet: {titled}");
        // What the node answers is found at once, under its cell.
        node_recalls(&mut opened, &asks[2]);
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  3 of 7"), "a cell, two rows: {titled}");
        // Typed on, the line that holds the word still is a row
        // meanwhile, the count of older ones, of other words, none.
        opened.type_in("s");
        let asks = opened.asks_afar();
        let said: Vec<String> = asks.iter().map(afar).collect();
        assert_eq!(said, ["keys: s2"], "the word typed on");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  2 of 6"), "a cell, one line: {titled}");
        node_recalls(&mut opened, &asks[0]);
        let asked = opened.asks_afar();
        assert!(asked.is_empty(), "an answer asked again: {asked:?}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert!(opened.rested_on().contains("The Mirror Builds"), "its cell");
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "wrote     The keys are cut.");
        opened.type_in("j");
        let older = "wrote     \u{2026} and 4 older lines hold keys";
        assert_eq!(opened.rested_on(), older, "the oldest counted too");
        // A log of its session read here stands before the node's.
        let folder = crate::wrote::Folder::of("afar");
        let wrote = [crate::wrote::typed("e1", "Keys read on this machine")];
        folder.log("2026-12-09T10-00-00-000Z_s2.jsonl", None, &wrote);
        let read = Answered::Wrote(folder.read(&["s2"]));
        opened.window.hear(Told::Reach(read)).expect("it hears");
        unlogged(&mut opened, &[]);
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  2 of 6"), "this machine's log: {titled}");
        let rows = opened.rows();
        let here = rows
            .iter()
            .any(|row| row.contains("Keys read on this machine"));
        assert!(here, "what was read here is no row: {rows:#?}");
        let asked = opened.asks_afar();
        assert!(
            asked.is_empty(),
            "a cell with a log here is asked of: {asked:?}"
        );
    }

    #[test]
    fn the_cells_the_node_answered_nothing_for_are_counted_beside_what_s_typed() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        let unlogged = |opened: &mut Opened, sessions: &[&str]| {
            let sessions = sessions.iter().map(|id| (*id).to_owned()).collect();
            let heard = Told::Reach(Answered::Unlogged(sessions));
            opened.window.hear(heard).expect("it hears");
        };
        let left_out = |opened: &Opened| {
            let rows = opened.rows();
            let said = rows.iter().find(|row| row.contains("not searched"));
            said.map(|row| row.trim().to_owned()).unwrap_or_default()
        };
        // The list of every cell looks a word up in what none wrote,
        // and so says nothing of what wasn't searched.
        unlogged(&mut opened, &["s1", "s2"]);
        opened.finds();
        opened.type_in("key");
        assert_eq!(left_out(&opened), "", "a list of cells");
        for _ in "key".chars() {
            opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        }
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/search");
        opened.returns(Instant::now());
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        node_lists(&mut opened, "Mirroring the rooms");
        assert_eq!(left_out(&opened), "", "nothing typed searches none");
        // Until the node answers, the word was looked for in neither
        // cell, which the row he types on says at its end.
        opened.type_in("/key");
        let asks = opened.asks_afar();
        let neither = left_out(&opened);
        let both = "  2 cells on other machines not searched";
        assert!(neither.ends_with(both), "not answered yet: {neither}");
        assert!(neither.contains("key"), "beside what's typed: {neither}");
        // It answers for the mirror and says nothing of the gate.
        node_recalls(&mut opened, &asks[2]);
        let gate = left_out(&opened);
        let one = "  1 cell on another machine not searched";
        assert!(gate.ends_with(one), "the gate alone: {gate}");
        // A log of the gate's read here leaves none unsearched.
        unlogged(&mut opened, &["s2"]);
        assert_eq!(left_out(&opened), "", "every cell was searched");
    }

    #[test]
    fn a_quest_s_list_asks_the_node_of_its_own_cells_and_by_no_quest_s_name() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        // Two cells work on one quest, called what its worst cell
        // is, and a third on another.
        let works = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": "QEST-ROOMS"});
        let other = json!({"key": "cell:OTHER1", "kind": "cell", "type": "session",
            "name": "OTHER1", "title": "π - Other Work - world", "id": "s3",
            "standing": "moving", "quest": "QEST-ELSE"});
        node_says(&mut opened, &[works("GATE01"), works("MIRROR"), other]);
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/que");
        let went = Instant::now();
        opened.returns(went);
        opened.returns(went + Duration::from_secs(2));
        // Until this machine's logs are read through, no cell is
        // known to have none; it is asked of the node as soon as
        // it is, the word typed already.
        opened.type_in("mirror");
        let asked = opened.asks_afar();
        assert!(asked.is_empty(), "no log was said unread: {asked:?}");
        let sessions = ["s1", "s2", "s3"].map(str::to_owned).to_vec();
        let heard = Told::Reach(Answered::Unlogged(sessions));
        opened.window.hear(heard).expect("it hears");
        let asks = opened.asks_afar();
        let last = asks.last().expect("the node is asked");
        assert_eq!(afar(last), "mirror: s1 s2", "the quest's cells alone");
        // The quest goes by the mirror's name, which is no name of
        // the gate's here, where it is every cell's.
        assert_eq!(last.sessions[0].all, ["mirror"], "a word the gate wrote");
        assert_eq!(
            last.sessions[1].any,
            ["mirror"],
            "a word the mirror goes by"
        );
        // Out in the search across every cell it stands for both.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("--/search");
        opened.returns(went + Duration::from_secs(4));
        opened.type_in("mirror");
        let asks = opened.asks_afar();
        let last = asks.last().expect("the node is asked");
        assert_eq!(
            afar(last),
            "mirror: s1 s2 s3",
            "every cell with no log here"
        );
        assert_eq!(last.sessions[0].any, ["mirror"], "its quest's name");
        assert_eq!(last.sessions[2].all, ["mirror"], "another quest's cell");
        // A session two cells name is asked of for neither.
        node_says(&mut opened, &[json!({"key": "cell:GATE01", "id": "s2"})]);
        let asks = opened.asks_afar();
        let last = asks.last().expect("the node is asked");
        assert_eq!(afar(last), "mirror: s3", "two cells name one session");
    }

    #[test]
    fn a_word_typed_over_a_quest_s_cells_is_searched_across_what_they_say() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        // Each cell works on a quest of its own.
        let alone = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": cell});
        node_says(&mut opened, &[alone("GATE01"), alone("MIRROR")]);
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/que");
        let went = Instant::now();
        opened.returns(went);
        opened.type_in("gat");
        opened.gathers();
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.gathers(), 1, "going in to a quest's cells");
        // Until the node has listed what the cells say, a word finds
        // a cell by what it goes by alone, as before: what it wrote
        // is no row either, its log read or not.
        let folder = crate::wrote::Folder::of("unlisted");
        let wrote = [crate::wrote::typed("e1", "Open the gate")];
        folder.log("2026-12-09T10-00-00-000Z_s1.jsonl", None, &wrote);
        let read = Answered::Wrote(folder.read(&["s1"]));
        opened.window.hear(Told::Reach(read)).expect("it hears");
        opened.type_in("gate");
        let titled = opened.starting("Gate on a Room  ");
        assert!(titled.ends_with("  1 of 1"), "by its name: {titled}");
        let none = Answered::Wrote(Written::new());
        opened.window.hear(Told::Reach(none)).expect("it hears");
        for _ in "gate".chars() {
            opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        }
        node_lists(&mut opened, "Mirroring the rooms");
        let titled = opened.starting("Gate on a Room  ");
        assert!(titled.ends_with("  1 of 1"), "nothing typed: {titled}");
        // Letters the gate says and doesn't go by keep that line
        // under it, and the mirror, which says them too, is another
        // quest's.
        opened.type_in("ing");
        let titled = opened.starting("Gate on a Room  ");
        assert!(titled.ends_with("  2 of 3"), "its cell and line: {titled}");
        let rows = opened.rows();
        let other = rows[..29].iter().any(|row| row.contains("Mirroring"));
        assert!(!other, "another quest's cell is searched: {rows:#?}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "now       Reading the room's log");
        // Return on the line goes to the cell that says it, which is
        // the one shown: the finder is put away over it.
        opened.asked();
        opened.returns(went + Duration::from_secs(4));
        let asked = opened.asked();
        let last = asked.last().map(String::as_str);
        assert_eq!(
            last,
            Some("look away"),
            "Return on a line of the cell shown"
        );
        assert!(!opened.window.floats(), "the finder wasn't put away");
    }

    #[test]
    fn a_cell_s_name_over_its_quest_unfolds_nothing_and_lines_not_come_are_said_so() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        // Both cells work on one quest, called what its worst cell is.
        let works = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": "QEST-ROOMS"});
        node_says(&mut opened, &[works("GATE01"), works("MIRROR")]);
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/que");
        let went = Instant::now();
        opened.returns(went);
        opened.gathers();
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.gathers(), 1, "going in to a quest's cells");
        let wipes = |opened: &mut Opened, typed: &str| {
            for _ in typed.chars() {
                opened.press(KeyCode::Backspace, KeyModifiers::NONE);
            }
        };
        // A word no cell goes by, looked for before the node lists
        // what they say, isn't said to be said by none; nor after a
        // gather that failed.
        opened.type_in("log");
        let unread = |opened: &Opened| {
            let rows = opened.rows();
            rows.iter().any(|row| row.contains("no lines have come"))
        };
        assert!(unread(&opened), "lines not come: {:#?}", opened.rows());
        let silent = Told::Reach(Answered::Lines(None));
        opened.window.hear(silent).expect("it hears");
        assert!(unread(&opened), "a gather failed: {:#?}", opened.rows());
        node_lists(&mut opened, "Mirroring the rooms");
        let titled = opened.starting("The Mirror Builds");
        assert!(titled.ends_with("  2 of 5"), "the gate's line: {titled}");
        wipes(&mut opened, "log");
        // A space is nothing typed: the cells alone are counted.
        opened.type_in(" ");
        let titled = opened.starting("The Mirror Builds");
        assert!(titled.ends_with("  2 of 2"), "a space typed: {titled}");
        wipes(&mut opened, " ");
        // What a cell goes by finds it and unfolds nothing it says.
        opened.type_in("gate");
        let titled = opened.starting("The Mirror Builds");
        assert!(titled.ends_with("  1 of 5"), "by its name: {titled}");
        wipes(&mut opened, "gate");
        // The quest is called what the mirror is, and its name
        // stands for no other cell of it: the gate's line isn't
        // found by the quest's name with a word the line holds.
        opened.type_in("builds log");
        let titled = opened.starting("The Mirror Builds");
        assert!(titled.ends_with("  0 of 5"), "the quest's name: {titled}");
        wipes(&mut opened, "builds log");
        // A line of the cell that isn't shown: the node's cells
        // changing under it asks again, and Return joins that cell.
        opened.type_in("mirroring");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "now       Mirroring the rooms");
        opened.gathers();
        node_says(&mut opened, &[]);
        assert_eq!(opened.gathers(), 1, "the node's cells changed under it");
        opened.asked();
        opened.returns(went + Duration::from_secs(4));
        let asked = opened.asked();
        let last = asked.last().map(String::as_str);
        assert_eq!(last, Some("join MIRROR"), "Return on another cell's line");
    }

    #[test]
    fn a_quest_s_name_searches_its_cells_and_no_lines_are_asked_for_with_no_finder() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        // Both cells work on one quest, called what its worst cell is.
        let works = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": "QEST-ROOMS"});
        node_says(&mut opened, &[works("GATE01"), works("MIRROR")]);
        assert_eq!(opened.gathers(), 0, "lines were asked for with no finder");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/search");
        opened.returns(Instant::now());
        node_lists(&mut opened, "Mirroring the rooms");
        // The mirror's name is the quest's, so the gate's line that
        // holds the word is found by it, and the mirror's own aren't.
        opened.type_in("mirror log");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  2 of 5"), "the gate's line: {titled}");
        // Each in a quest of its own, the gate goes by the mirror's
        // name no more.
        let alone = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": cell});
        node_says(&mut opened, &[alone("GATE01"), alone("MIRROR")]);
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  0 of 5"), "by another's quest: {titled}");
        node_says(&mut opened, &[works("GATE01"), works("MIRROR")]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("j");
        assert_eq!(opened.rested_on(), "now       Reading the room's log");
        // Put away, it asks nothing as the node's cells change.
        opened.gathers();
        runs(&mut opened, "q");
        node_says(&mut opened, &[]);
        assert_eq!(
            opened.gathers(),
            0,
            "lines were asked for by a finder put away"
        );
        // And what the node lists late is of a list nobody reads,
        // though it come between the two keys that float the next:
        // a finder floated after holds none of it.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(" ");
        node_lists(&mut opened, "Mirroring the rooms");
        opened.type_in("f");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-");
        let unread = opened.starting("Search  ");
        assert!(
            unread.ends_with("  0"),
            "lines as old as the last: {unread}"
        );
        // Unlisted, the search says so whatever is typed, and what a
        // cell asks is no row of it, as if that were all it said.
        let asks = json!({"key": "cell:MIRROR", "asks": "Which room?"});
        node_says(&mut opened, &[asks]);
        opened.type_in("/search");
        opened.returns(Instant::now());
        opened.type_in("which");
        let unlisted = "no cell's lines have come from the node";
        assert_eq!(opened.starting("no cell"), unlisted);
        node_lists(&mut opened, "Mirroring the rooms");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  2 of 6"), "once listed: {titled}");
    }

    #[test]
    fn what_he_said_to_a_cell_is_a_row_of_the_search_as_the_node_says_it() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/search");
        opened.returns(Instant::now());
        node_lists(&mut opened, "Mirroring the rooms");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  5 of 5"), "nothing said yet: {titled}");
        // The search follows the node while it floats: what he says
        // to a cell is a row under it, and counted.
        let changed = json!({"key": "said:t1", "kind": "said", "address": "MIRROR",
            "text": "Rebuild it", "at": "2026-12-08T11:00:00Z"});
        let heard = Told::Node(Heard::Said(json!({"changed": [changed]})));
        opened.window.hear(heard).expect("it hears");
        let titled = opened.starting("Search  ");
        assert!(titled.ends_with("  6 of 6"), "one thing said: {titled}");
        assert_eq!(opened.starting("you said"), "you said  Rebuild it");
    }

    #[test]
    fn what_he_said_is_a_list_a_level_in_and_return_on_one_opens_the_cell_it_went_to() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let says = |opened: &mut Opened, talk: &str, to: &str, text: &str, minute: u8| {
            let changed = json!({"key": format!("said:{talk}"), "kind": "said", "address": to,
                "text": text, "at": format!("2026-12-08T11:{minute:02}:00Z")});
            let heard = Told::Node(Heard::Said(json!({"changed": [changed]})));
            opened.window.hear(heard).expect("it hears");
        };
        says(&mut opened, "t1", "MIRROR", "rebuild it", 0);
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-/said");
        let went = Instant::now();
        opened.returns(went);
        let titled = opened.starting("Said  ");
        assert!(titled.ends_with("  1 of 1"), "one thing said: {titled}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The list follows the node while it floats: what he says
        // next is its first row, and the choice stays on its own.
        says(&mut opened, "t2", "GONE99", "are you there", 5);
        let titled = opened.starting("Said  ");
        assert!(
            titled.ends_with("  2 of 2"),
            "the newer isn't listed: {titled}"
        );
        let kept = opened.rested_on();
        assert!(
            kept.starts_with("rebuild it  "),
            "the choice left his words: {kept}"
        );
        // A row this narrow gives up the cell's name, which the
        // preview says, as the node now calls it.
        let rows = opened.rows();
        let named = rows
            .iter()
            .any(|row| row.trim_end().ends_with("  The Mirror Builds"));
        assert!(named, "the cell his words went to isn't named: {rows:#?}");
        let titled = rows.iter().any(|row| row.contains("\u{3c0} - The Mirror"));
        assert!(
            !titled,
            "the cell is named by its window's title: {rows:#?}"
        );
        opened.type_in("k");
        let newest = opened.rested_on();
        assert!(
            newest.starts_with("are you there  ") && newest.ends_with("  GONE99"),
            "the newest isn't first, by its address: {newest}"
        );
        // Return on words that went to a cell the node holds no more
        // opens nothing, which the line says.
        opened.asked();
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(opened.asked(), [""; 0], "a cell that's gone was asked for");
        assert_eq!(under(&opened), "nothing to open: GONE99 is gone");
        // What's typed finds by his words or their cell, and Return
        // on one opens the cell it went to.
        opened.type_in("/mirror");
        let titled = opened.starting("Said  ");
        assert!(titled.ends_with("  1 of 2"), "one answers: {titled}");
        opened.returns(went + Duration::from_secs(4));
        assert_eq!(opened.asked(), ["join MIRROR"]);
    }

    /// A shell that writes as a session does: an answer on the plain
    /// ground, two rows of a box on a ground of their own, and an
    /// answer after them.
    const TALKED: &str = "printf 'I looked at it.\\n\\n'; \
        printf '\\033[48;5;236m $ ls \\033[m\\n\\033[48;5;236m src \\033[m\\n'; \
        printf 'It is the key.\\nready\\n'; sleep 30";

    /// The window's rows as the float over them reads, without the
    /// six squares of the cell that show at its left in a window of
    /// sixty.
    fn floated(opened: &Opened) -> Vec<String> {
        let within = |row: &String| {
            let within: String = row.chars().skip(6).collect();
            within.trim().to_owned()
        };
        opened.rows().iter().map(within).collect()
    }

    /// The float's title, with how many rows it lists, and the row
    /// its choice rests on.
    fn outlined(opened: &Opened) -> (String, String) {
        let rows = floated(opened);
        let caret = opened.window.frame().caret.expect("a caret");
        let titled = rows.iter().find(|row| row.starts_with("Outline  "));
        let chosen = rows[usize::from(caret.row)].clone();
        (titled.cloned().unwrap_or_default(), chosen)
    }

    /// The rows of the finder's preview, which is under its list in
    /// a window of sixty: those from the last that reads as `first`
    /// alone.
    fn previewed(opened: &Opened, first: &str) -> Vec<String> {
        let rows = floated(opened);
        let from = rows.iter().rposition(|row| row == first);
        rows[from.unwrap_or(rows.len())..].to_vec()
    }

    #[test]
    fn g_o_lists_the_parts_of_the_cell_s_screen_and_return_goes_to_the_one_chosen() {
        let mut opened = opened_in(TALKED, (60, 25));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gO");
        // The keys are the list's from the first, and the choice is
        // on the part he stands in: the cell's cursor is under its
        // last answer.
        let (titled, chosen) = outlined(&opened);
        assert!(titled.ends_with("  3 of 3"), "three parts: {titled}");
        assert_eq!(chosen, "It is the key.");
        let asked = opened.asked();
        assert!(asked.is_empty(), "a part has no session: {asked:?}");
        assert_eq!(previewed(&opened, "It is the key.")[1], "ready");
        // The box between the answers is one row, said as a closed
        // fold is, and its lines are the preview.
        opened.type_in("k");
        assert_eq!(outlined(&opened).1, "+-- 2 lines: $ ls");
        assert_eq!(previewed(&opened, "$ ls")[..2], ["$ ls", "src"]);
        opened.type_in("k");
        assert_eq!(outlined(&opened).1, "I looked at it.");
        // What's typed finds the parts that hold it in any line, and
        // one is shown from the line that does.
        opened.type_in("/SRC");
        let (titled, _) = outlined(&opened);
        assert!(titled.ends_with("  1 of 3"), "one part holds it: {titled}");
        assert_eq!(previewed(&opened, "src")[..2], ["src", ""]);
        let above = floated(&opened).iter().any(|row| row == "$ ls");
        assert!(!above, "the preview begins over the line that holds it");
        // Return puts the list away and goes to that line, the keys
        // the window's still.
        let went = Instant::now();
        opened.returns(went);
        let rows = opened.rows();
        let floats = rows.iter().any(|row| row.contains("Outline"));
        assert!(!floats, "the finder still floats: {rows:#?}");
        assert!(in_normal(&opened), "{:?}", rows[23]);
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!((caret.column, caret.row), (1, 3), "the line that holds it");
        // The outline floats again on the part he is in now. `-` goes
        // out to the list that names it, on its row, and Return goes
        // in to it again, on its first part.
        opened.type_in("gO");
        assert_eq!(outlined(&opened).1, "+-- 2 lines: $ ls");
        opened.type_in("-");
        let (_, named) = outlined(&opened);
        assert!(named.starts_with("Outline  "), "{named}");
        assert!(named.ends_with("  3"), "three parts: {named}");
        opened.returns(went + Duration::from_secs(4));
        assert_eq!(outlined(&opened).1, "+-- 2 lines: $ ls");
        opened.returns(went + Duration::from_secs(8));
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!((caret.column, caret.row), (1, 2), "the box's first line");
        // An outline closed leaves no list of parts behind it: the
        // finder floated next lists cells.
        opened.type_in("gO");
        opened.type_in("ZZ");
        opened.finds();
        let rows = floated(&opened);
        let titled = rows.iter().find(|row| row.starts_with("Cells  "));
        assert!(titled.is_some(), "the finder lists no cells: {rows:#?}");
    }

    #[test]
    fn help_lists_the_portal_s_keys_under_where_each_works_and_only_reads_them() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let all = crate::help::holds();
        let whole = format!("  {all} of {all}");
        // Each way lists every key, the keys the list's from the
        // first and the choice on the first place keys work in.
        let lists = |opened: &Opened, by: &str| {
            let titled = opened.starting("Keys  ");
            assert!(titled.ends_with(&whole), "{by} lists {titled:?}");
            let place = opened.rested_on();
            assert!(
                place.starts_with("While the cell has the keys  ") && place.ends_with("  6"),
                "{by} rests on {place:?}"
            );
        };
        opened.press(KeyCode::F(1), KeyModifiers::NONE);
        lists(&opened, "F1");
        opened.type_in("ZZ");
        opened.type_in(" ?");
        lists(&opened, "Space ?");
        opened.type_in("ZZ");
        // The command lists them over a list that floats too, in
        // that list's place.
        let went = Instant::now();
        opened.type_in(":Ex");
        opened.returns(went);
        let cells = opened.starting("Cells  ");
        assert!(!cells.is_empty(), "no cells listed: {:#?}", opened.rows());
        opened.type_in(":help");
        opened.returns(went + Duration::from_secs(2));
        lists(&opened, ":help");
        assert_eq!(opened.starting("Cells  "), "", "the cells are listed still");
        // A key is a row under its place, and the preview says where
        // it works and, whole, what it does.
        opened.type_in("j");
        let leaves = "Escape         Take the keys from the cell";
        assert_eq!(opened.rested_on(), leaves);
        // The node's word of its cells moves nothing here: the
        // choice stays on its key.
        let heard = Told::Node(Heard::Answer(json!({"changed": []})));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(opened.rested_on(), leaves, "the node moved the choice");
        let place = "while the cell has the keys";
        assert_eq!(
            previewed(&opened, "Escape")[..4],
            ["Escape", place, "", "Take the keys from the cell"]
        );
        // Return opens nothing and presses no key, which it says,
        // and the list stays.
        opened.returns(went + Duration::from_secs(4));
        let said = under(&opened);
        let read = "nothing to open: Escape is pressed";
        assert!(said.starts_with(read), "{said:?}");
        assert_eq!(opened.rested_on(), leaves, "Return moved the choice");
        // A key is no cell, so dd closes nothing and says so.
        opened.type_in("dd");
        assert_eq!(under(&opened), "no cell on this row to close");
        // What's typed finds keys by what they do, each under the
        // place it works in: the two that close the window.
        opened.type_in("/leaving the cell running");
        let titled = opened.starting("Keys  ");
        assert!(titled.ends_with(&format!("  3 of {all}")), "{titled:?}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let found = opened.rested_on();
        assert!(
            found.starts_with("In Normal  ") && found.ends_with("  2"),
            "{found:?}"
        );
        // What follows the command's name is typed over the list.
        opened.type_in(":h asks whether");
        opened.returns(went + Duration::from_secs(6));
        let titled = opened.starting("Keys  ");
        assert!(titled.ends_with(&format!("  3 of {all}")), "{titled:?}");
        assert_eq!(opened.starting(">"), "> asks whether");
        // `-` goes out to the list that names every list, on the row
        // of the keys, and `:q` closes it, the keys the window's.
        opened.type_in("-");
        let named = opened.rested_on();
        assert!(
            named.starts_with("Keys  ") && named.ends_with(&format!("  {all}")),
            "{named:?}"
        );
        let holds = "every key here, under where it works";
        let said = opened.rows().iter().any(|row| row.contains(holds));
        assert!(
            said,
            "the list isn't said to hold them: {:#?}",
            opened.rows()
        );
        opened.type_in(":q");
        opened.returns(went + Duration::from_secs(8));
        let rows = opened.rows();
        let floats = rows.iter().any(|row| row.contains("Portal"));
        assert!(!floats, "the finder still floats: {rows:#?}");
        assert!(in_normal(&opened), "{:?}", rows[23]);
    }

    #[test]
    fn a_bracket_twice_goes_from_part_to_part_of_the_cell_s_screen() {
        let mut opened = opened_in(TALKED, (60, 25));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a caret");
            (caret.column, caret.row)
        };
        // He's under the last answer: back is its first line, then
        // the box's over it, then the first answer's.
        opened.type_in("[[");
        assert_eq!(stands(&opened), (0, 4), "the answer he's under");
        opened.type_in("[[");
        assert_eq!(stands(&opened), (1, 2), "the box over it");
        opened.type_in("[[");
        assert_eq!(stands(&opened), (0, 0), "the first answer");
        // A count goes that many parts on.
        opened.type_in("2]]");
        assert_eq!(stands(&opened), (0, 4), "two parts on");
        // Past the last part is the screen's last line, where G goes,
        // and back from there is the last part's start.
        opened.type_in("]]");
        let past = stands(&opened);
        opened.type_in("[[");
        assert_eq!(stands(&opened), (0, 4), "back from under every part");
        opened.type_in("G");
        assert_eq!(stands(&opened), past, "past the last part");
        let rows = opened.rows();
        assert!(in_normal(&opened), "{:?}", rows[23]);
    }

    #[test]
    fn z_and_a_fold_s_key_close_and_open_the_boxes_of_the_cell_s_screen_where_they_are() {
        let mut opened = opened_in(TALKED, (60, 25));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Under the last answer he's in no fold, said as Vim says it.
        opened.type_in("zc");
        assert_eq!(under(&opened), "No fold found");
        opened.type_in("zM");
        let closed = ["+-- 2 lines: $ ls", "It is the key.", "ready"];
        assert_eq!(opened.rows()[2..5], closed, "every fold closed");
        // Back two parts he's on the box, which its own keys open,
        // close again and open with every other.
        opened.type_in("[[[[zo");
        let open = [" $ ls", " src", "It is the key."];
        assert_eq!(opened.rows()[2..5], open, "the fold he's on opened");
        opened.type_in("za");
        assert_eq!(opened.rows()[2..5], closed, "the fold he's on turned about");
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!((caret.column, caret.row), (0, 2), "not on the fold's row");
        opened.type_in("zR");
        assert_eq!(opened.rows()[2..5], open, "every fold opened");
    }

    #[test]
    fn return_on_a_part_goes_to_where_it_is_once_the_cell_has_drawn_its_screen_again() {
        // A session draws its whole screen again as it goes on,
        // clearing what scrolled off it too: here with three rows
        // more over what it held.
        let script = "stty -echo; printf 'I looked at it.\\n\\n'; \
            printf '\\033[48;5;236m $ ls \\033[m\\n'; printf 'It is the key.\\nready\\n'; \
            read -r go; printf '\\033[2J\\033[H\\033[3J'; printf 'Earlier.\\n\\n'; \
            printf '\\033[48;5;236m $ pwd \\033[m\\n'; printf 'I looked at it.\\n\\n'; \
            printf '\\033[48;5;236m $ ls \\033[m\\n'; printf 'It is the key.\\ndone\\n'; \
            sleep 30";
        let mut opened = opened_in(script, (60, 25));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gO");
        assert_eq!(outlined(&opened).1, "It is the key.");
        opened.told_until("done");
        // The list is as the screen was when he asked for it, and
        // Return reads where the part it names is now.
        opened.returns(Instant::now());
        let rows = opened.rows();
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!(rows[usize::from(caret.row)], "It is the key.");
        assert_eq!((caret.column, caret.row), (0, 6), "where it is now");
    }

    #[test]
    fn return_on_a_part_the_cell_has_drawn_over_lists_the_parts_as_they_are_now() {
        let script = "stty -echo; printf 'I looked at it.\\n\\n'; \
            printf '\\033[48;5;236m $ ls \\033[m\\n'; printf 'It is the key.\\nready\\n'; \
            read -r go; printf '\\033[2J\\033[H\\033[3J'; printf 'Begun anew.\\ndone\\n'; \
            sleep 30";
        let mut opened = opened_in(script, (60, 25));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gO");
        assert_eq!(outlined(&opened).1, "It is the key.");
        opened.told_until("done");
        // The part he chose is on the screen no more, so Return goes
        // nowhere: the list stays, of the parts there now, and says
        // why.
        opened.returns(Instant::now());
        let (titled, chosen) = outlined(&opened);
        assert!(titled.ends_with("  1 of 1"), "one part now: {titled}");
        assert_eq!(chosen, "Begun anew.");
        let said = under(&opened);
        assert!(said.contains("the screen changed"), "{said:?}");
        // And Return on what's there now goes to it.
        opened.returns(Instant::now() + Duration::from_secs(4));
        let caret = opened.window.frame().caret.expect("a caret");
        assert_eq!((caret.column, caret.row), (0, 0), "the part that's there");
    }

    #[test]
    fn g_o_in_a_window_with_no_room_for_a_finder_says_so_and_the_next_finder_lists_cells() {
        let mut opened = opened_in(TALKED, (60, 9));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gO");
        let rows = opened.rows();
        assert!(
            names_normal(&rows[7]) && rows[8].contains("no room"),
            "{:?}",
            &rows[7..]
        );
        let grown = Told::Terminal(Event::Resize(60, 25), Instant::now());
        opened.window.hear(grown).expect("it hears");
        opened.type_in(" f");
        let rows = floated(&opened);
        let titled = rows.iter().find(|row| row.starts_with("Cells  "));
        assert!(titled.is_some(), "the finder lists no cells: {rows:#?}");
    }

    #[test]
    fn the_receptors_are_a_list_a_level_in_and_return_on_one_opens_nothing() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let senses = |opened: &mut Opened, source: &str, state: &str, today: u64| {
            let name = format!("{source}@kestrel");
            let changed = json!({"key": format!("cell:{name}"), "kind": "cell",
                "type": "receptor", "name": name, "machine": "kestrel", "state": state,
                "wanted": 1, "counts": {"hour": 0, "today": today, "addressed": 1}});
            let heard = Told::Node(Heard::Answer(json!({"changed": [changed]})));
            opened.window.hear(heard).expect("it hears");
        };
        senses(&mut opened, "slack", "reading", 12);
        senses(&mut opened, "mail", "failing", 5);
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // A receptor is no row of the list of every cell. Out a level
        // and in to the receptors: the one that fails first, each
        // ending in what it brought in today.
        let cells = opened.starting("Cells  ");
        assert!(cells.ends_with("  2 of 2"), "a receptor is a cell: {cells}");
        opened.type_in("-/rec");
        let went = Instant::now();
        opened.returns(went);
        let titled = opened.starting("Receptors  ");
        assert!(titled.ends_with("  2 of 2"), "two receptors: {titled}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let first = opened.rested_on();
        assert!(
            first.starts_with("mail@kestrel  ") && first.ends_with("  5 today, 1 to you"),
            "the one that fails isn't first, or its counts are off: {first}"
        );
        // Return on a receptor opens nothing and asks the node nothing,
        // which the line says; the list stays as it was.
        opened.asked();
        opened.returns(went + Duration::from_secs(2));
        assert_eq!(
            opened.asked(),
            [""; 0],
            "Return on a receptor asked the node"
        );
        assert_eq!(
            under(&opened),
            "nothing to open: mail@kestrel is a receptor"
        );
        // From the find line Return says the same, until his next key.
        opened.type_in("i");
        opened.returns(went + Duration::from_secs(4));
        let said = |opened: &Opened| under(opened).contains("nothing to open");
        assert!(said(&opened), "Return from the find line said nothing");
        opened.type_in("m");
        assert!(!said(&opened), "the note outlived the next key typed");
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let titled = opened.starting("Receptors  ");
        assert!(
            titled.ends_with("  2 of 2"),
            "Return left the list: {titled}"
        );
        // The list follows the node, and the choice its receptor: one
        // that fails now comes before the one chosen, which reads.
        senses(&mut opened, "slack", "failing", 12);
        senses(&mut opened, "mail", "reading", 6);
        let kept = opened.rested_on();
        assert!(
            kept.starts_with("mail@kestrel  ") && kept.ends_with("  6 today, 1 to you"),
            "the choice left its receptor, or its row is stale: {kept}"
        );
        opened.type_in("k");
        let ahead = opened.rested_on();
        assert!(
            ahead.starts_with("slack@kestrel  ") && ahead.ends_with("  12 today, 1 to you"),
            "the one that fails now isn't before it: {ahead}"
        );
        // What's typed narrows them, and - comes out onto their row
        // with what he typed there.
        opened.type_in("/sla");
        let titled = opened.starting("Receptors  ");
        assert!(titled.ends_with("  1 of 2"), "one answers: {titled}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("-");
        assert_eq!(opened.starting(">"), "> rec", "his find of the list");
        let left = opened.rested_on();
        assert!(
            left.starts_with("Receptors  ") && left.ends_with("  2"),
            "the choice isn't on the list he came out of: {left}"
        );
    }

    #[test]
    fn a_list_a_level_in_is_narrowed_by_what_s_typed_and_follows_the_node() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let listed = |opened: &Opened, words: &str| {
            let rows = opened.rows();
            rows.iter().any(|row| row.trim().starts_with(words))
        };
        let stands = |opened: &mut Opened, gate: &str, mirror: &str| {
            let gate = json!({"key": "cell:GATE01", "standing": gate});
            let mirror = json!({"key": "cell:MIRROR", "standing": mirror});
            let heard = Told::Node(Heard::Answer(json!({"changed": [gate, mirror]})));
            opened.window.hear(heard).expect("it hears");
        };
        stands(&mut opened, "needs-you", "needs-you");
        // Out a level what's typed narrows the lists by their titles,
        // and Return at the prompt goes in with the keys still the
        // prompt's, so what's typed on narrows the list gone into.
        opened.type_in("-/need");
        assert!(listed(&opened, "Portal  "), "{:#?}", opened.rows());
        assert!(!listed(&opened, "Cells  "), "a title that doesn't answer");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert!(listed(&opened, "Needs you  "), "{:#?}", opened.rows());
        assert!(
            listed(&opened, "W The Mirror Builds"),
            "{:#?}",
            opened.rows()
        );
        assert!(listed(&opened, "W Gate on a Room"), "{:#?}", opened.rows());
        assert_eq!(opened.window.modes.mode, Mode::Find(String::new()));
        opened.type_in("gat");
        assert!(listed(&opened, "W Gate on a Room"), "{:#?}", opened.rows());
        assert!(
            !listed(&opened, "W The Mirror"),
            "a cell that doesn't answer"
        );
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Neither needs him any longer: the list has nothing in it,
        // and says so in its own words.
        stands(&mut opened, "moving", "quiet");
        assert!(listed(&opened, "no cell needs you"), "{:#?}", opened.rows());
        // Out and in again is every cell, as the finder first
        // floated.
        opened.type_in("-");
        let caret = opened.window.frame().caret.expect("a caret");
        let left = opened.rows()[usize::from(caret.row)].trim().to_owned();
        assert!(
            left.starts_with("Needs you  ") && left.ends_with("  0"),
            "the choice left it, or it counts cells that have gone: {left}"
        );
        assert!(
            listed(&opened, "> need"),
            "his find didn't come out with him"
        );
        opened.type_in("/");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gg");
        opened.asked();
        opened.returns(Instant::now() + Duration::from_secs(2));
        assert!(listed(&opened, "Cells  "), "{:#?}", opened.rows());
        assert_eq!(opened.asked(), ["look GATE01"]);
    }

    #[test]
    fn return_on_the_cell_already_here_leaves_him_in_normal_where_he_stood() {
        let mut opened = opened_in(
            "seq 40; echo ready; read -r word; echo got $word; sleep 30",
            (60, 15),
        );
        opened.until("ready");
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        let back = opened.window.joined.back();
        assert_ne!(back, 0, "nothing was scrolled back");
        opened.type_in(" f");
        opened.type_in("gate");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        // Nothing was opened, so nothing moves: the list goes, and
        // the keys are the window's as they are over any cell shown.
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        assert_eq!(
            opened.window.joined.back(),
            back,
            "the view moved under a list that opened nothing"
        );
        let line = &opened.rows()[13];
        assert!(names_normal(line), "the line doesn't say Normal: {line:?}");
        // The cell has the keys once he asks, at its newest.
        opened.gives();
        assert_eq!(opened.window.joined.back(), 0, "i left the view back");
        opened.type_in("x");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got x");
    }

    #[test]
    fn lines_he_reads_back_are_still_shown_once_the_cell_has_drawn_all_its_talk_again() {
        // A session draws all its talk again when a line above what
        // it shows has changed, clearing what scrolled off first.
        let mut opened = opened_in(
            "stty -echo; all=$(seq 60); echo \"$all\"; echo ready; read -r go; \
             printf '\\033[2J\\033[H\\033[3J%s\\nagain\\n' \"$all\"; sleep 30",
            (60, 15),
        );
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        let was = opened.rows();
        assert_eq!(opened.window.joined.back(), 12, "how far back {was:?}");
        opened.told_until("again");
        // The line under them still says how far back they are.
        assert_eq!(at_left(&was[13]), "NOR 12 lines back", "the line: {was:?}");
        assert_eq!(opened.rows(), was);
    }

    #[test]
    fn lines_he_reads_on_the_cell_s_newest_stay_shown_while_it_goes_on_and_the_line_says_so() {
        let mut opened = opened_in(
            "stty -echo; seq 30; echo ready; read -r go; seq 31 40; echo done; sleep 30",
            (60, 15),
        );
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("kk");
        let was = opened.rows();
        assert_eq!(
            at_left(&was[13]),
            "NOR",
            "the view isn't on the newest: {was:?}"
        );
        opened.told_until("done");
        let now = opened.rows();
        // The view went on the two lines that put his margin under
        // the 30 he's on, as his editor's window does, and no more.
        assert_eq!(now[..10], was[2..12], "the lines he was reading are gone");
        // The rows under them have what the cell wrote there.
        assert_eq!(was[12], "");
        assert_eq!(now[10..13], ["31", "32", "33"]);
        assert_eq!(at_left(&now[13]), "NOR 9 lines back");
        // And G is the cell's newest.
        opened.press(KeyCode::Char('G'), KeyModifiers::SHIFT);
        let now = opened.rows();
        assert_eq!((now[11].as_str(), at_left(&now[13])), ("done", "NOR"));
    }

    #[test]
    fn a_search_typed_while_the_cell_goes_on_leaves_the_lines_he_reads_where_they_are() {
        let mut opened = opened_in(
            "stty -echo; seq 30; echo ready; read -r go; seq 31 40; echo done; sleep 30",
            (60, 15),
        );
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("kk/");
        let was = opened.rows();
        assert_eq!((was[10].as_str(), was[14].as_str()), ("30", "/"));
        assert_eq!(at_left(&was[13]), "CMD");
        opened.told_until("done");
        // The next 3 after the 30 he was on is the 31 the cell wrote
        // under what's shown, and not one sought from its newest: the
        // view goes after it only as far as keeps his margin under it.
        opened.type_in("3");
        let now = opened.rows();
        assert_eq!(now[..8], was[4..12], "the view went elsewhere");
        assert_eq!((now[8].as_str(), now[14].as_str()), ("31", "/3"));
        // Given up, he's on the 30 still, the lines where they were.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let now = opened.rows();
        assert_eq!(now[..12], was[..12], "given up, the lines moved");
        assert_eq!(at_left(&now[13]), "NOR 11 lines back");
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        assert_eq!((caret.column, caret.row), (0, 10));
    }

    // Linux alone lists a process where this looks for the join left.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_cell_chosen_is_joined_in_this_one_s_place_and_the_join_left_is_heard_no_more() {
        let mut opened = opened_in("echo ready $$; exec sleep 30", (60, 15));
        let (rows, _) = opened.until("ready");
        let left = rows[0].trim_start_matches("ready ").to_owned();
        assert!(
            left.parse::<u32>().is_ok() && !crate::cell::gone(&left),
            "the join didn't say its process: {left:?}"
        );
        opened.finds();
        opened.type_in("mirror");
        let chose = Instant::now();
        opened.returns(chose);
        said_in_normal(&opened, "opening The Mirror Builds");
        assert_eq!(
            opened.asked().last().map(String::as_str),
            Some("join MIRROR")
        );
        // The node's answer, as the thread that asks one would say it:
        // of the cell as it stood when it was asked for.
        let joined = joins(
            &opened,
            "MIRROR",
            "echo the mirror; read -r word; echo got [$word]; sleep 30",
        );
        // A key let go, and the window's focus, are no key pressed; and
        // what the node says of another cell is of nothing asked.
        let let_go = KeyEvent::new_with_kind(
            KeyCode::Char('f'),
            KeyModifiers::NONE,
            crossterm::event::KeyEventKind::Release,
        );
        for event in [Event::Key(let_go), Event::FocusLost, Event::FocusGained] {
            let said = Told::Terminal(event, Instant::now());
            opened.window.hear(said).expect("it hears");
        }
        let other = refuses(&opened, "GATE01");
        opened.window.hear(other).expect("it hears");
        assert!(
            under(&opened).starts_with("opening The Mirror Builds"),
            "the cell asked for was given up for nothing Joel pressed: {:?}",
            opened.rows()
        );
        // The node says the mirror quiet before it says how it's joined.
        let moved = json!({"changed": [{"key": "cell:MIRROR", "standing": "quiet"}]});
        let heard = Told::Node(Heard::Answer(moved));
        opened.window.hear(heard).expect("it hears");
        opened.window.hear(joined).expect("it hears");
        let (rows, ended) = opened.until("the mirror");
        assert_eq!(ended, None, "the join left ended the window as it hung up");
        assert_eq!(rows[0], "the mirror");
        let shown = &opened.window.cell;
        assert_eq!(
            (shown.name.as_str(), shown.standing),
            ("The Mirror Builds", Standing::Quiet),
            "the cell now shown isn't as the node holds it"
        );
        assert_eq!(
            rows[13], "NOR",
            "the line said more than the mode with no cell needing him"
        );
        // Return still held from choosing it is nobody's, by the
        // clock of the keys and not of how long the cell took: it's
        // typed into neither cell, and gives this one no keys as a
        // Return pressed in Normal would.
        opened.returns(chose + Duration::from_millis(200));
        opened.returns(chose + Duration::from_millis(225));
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "Return held gave the cell opened the keys"
        );
        opened.gives();
        opened.type_in("x");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let (rows, _) = opened.until("got [");
        assert_eq!(
            rows[1..3],
            ["x", "got [x]"],
            "Return held was typed into the cell opened"
        );
        let written = String::from_utf8_lossy(&opened.window.aside).into_owned();
        assert!(
            written.contains("]0;π - The Mirror Builds - world\u{7}"),
            "the terminal's title still names the cell left"
        );
        // The join left is hung up on and goes, the cell it joined
        // running on wherever it's held.
        let started = Timed::start();
        while !crate::cell::gone(&left) {
            assert!(
                started.within(PATIENCE),
                "the join left, {left}, was never hung up on: it {}",
                started.said(PATIENCE)
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        // What the join left says of its own end is nothing to the
        // window now.
        let left = opened
            .window
            .hear(Told::Cell(0, Said::Exit))
            .expect("it hears");
        assert_eq!(left, None, "a join the window left ended it");
    }

    #[test]
    fn a_cell_with_nothing_to_join_is_said_on_the_line_and_the_window_stays() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.type_in("mirror");
        let chose = Instant::now();
        opened.returns(chose);
        let refused = refuses(&opened, "MIRROR");
        opened.window.hear(refused).expect("it hears");
        // Return still held neither wipes what's said nor goes back.
        opened.returns(chose + Duration::from_millis(200));
        let rows = opened.rows();
        assert_eq!(rows[0], "ready", "the window left its cell");
        assert!(
            names_normal(&rows[13]) && rows[14].ends_with("MIRROR has nothing to join"),
            "{:?}",
            &rows[13..]
        );
    }

    /// A window 50 columns wide that has asked, through the finder,
    /// for a cell whose name runs longer than a note keeps of it.
    fn asked_for_a_long_name() -> Opened {
        let mut opened = opened_in("echo ready; sleep 30", (50, 15));
        opened.until("ready");
        let long = json!({"changed": [{"key": "cell:MIRROR",
            "title": "\u{3c0} - The Mirror Builds Each Night And Polishes Itself - world"}]});
        opened
            .window
            .hear(Told::Node(Heard::Answer(long)))
            .expect("it hears");
        opened.finds();
        opened.type_in("mirror");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened
    }

    #[test]
    fn a_note_s_first_part_is_short_enough_for_a_line_that_sheds_the_rest() {
        let mut opened = asked_for_a_long_name();
        let leaves = "opening The Mirror Builds Each\u{2026} \u{b7} Esc leaves it";
        assert_eq!(under(&opened), leaves);
        // A failure whose own first words run long is said after a
        // short part, which is all a line this wide keeps of it.
        let cell = cells::at(&opened.window.held, "MIRROR").expect("it's held");
        let silent = "the node isn't answering at /run/user/1000/mycelium/work.sock";
        let failure = Failure::new(Exit::Unavailable, silent).because("it said nothing");
        let refused = Answered::Words(Box::new(cell), Err(failure));
        opened.window.hear(Told::Reach(refused)).expect("it hears");
        assert_eq!(under(&opened), "can't open The Mirror Builds Each\u{2026}");
        assert_eq!(
            opened.window.modes.note.as_deref().map(<[String]>::len),
            Some(3),
            "the failure's own words were dropped from a wider line"
        );
    }

    #[test]
    fn a_failed_open_cut_by_a_narrow_line_says_it_failed_before_it_names_the_cell() {
        let mut opened = asked_for_a_long_name();
        let cell = cells::at(&opened.window.held, "MIRROR").expect("it's held");
        let failure = Failure::new(Exit::Unavailable, "").because("it said nothing");
        let refused = Answered::Words(Box::new(cell), Err(failure));
        opened.window.hear(Told::Reach(refused)).expect("it hears");
        let narrowed = Told::Terminal(Event::Resize(30, 15), Instant::now());
        opened.window.hear(narrowed).expect("it hears");
        // A row too narrow cuts a note from its end, so a name that
        // led would be all that's left of it, and would read as the
        // cell he had come to.
        assert_eq!(under(&opened), "can't open The Mirror Builds\u{2026}");
    }

    #[test]
    fn a_key_is_timed_by_when_the_terminal_read_it_whenever_the_window_hears_it() {
        let mut opened = opened(TWICE);
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let gave = Instant::now();
        opened.returns(gave);
        opened.returns(gave + Duration::from_millis(200));
        // Heard at once, and pressed two seconds on by the terminal's
        // clock: a Return of its own, with no key between. The cell
        // reads two lines, so one Return too many would show.
        opened.returns(gave + Duration::from_secs(2));
        opened.type_in("x");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got [][x]");
    }

    #[test]
    fn return_pressed_again_as_a_cell_opens_is_typed_into_neither_cell_and_it_still_opens() {
        // Pressed again while a slow node is waited on, and held; or
        // pressed as the cell appears, long after it was chosen.
        for waited in [true, false] {
            let (mut opened, now) = chose_the_mirror_long_ago();
            let again = if waited {
                opened.returns(now + Duration::from_secs(2));
                now + Duration::from_secs(2)
            } else {
                now
            };
            let joined = joins(&opened, "MIRROR", TWICE);
            opened.window.hear(joined).expect("it hears");
            // Every Return read in the half second after the cell
            // appears is nobody's, the second as the first: none
            // gives the cell the keys, as Return in Normal would.
            for wait in [100, 400] {
                opened.returns(again + Duration::from_millis(wait));
            }
            assert_eq!(
                opened.window.modes.mode,
                Mode::Normal,
                "a Return he couldn't have meant for it gave the cell the keys"
            );
            // Long after, Return alone is Normal's, and gives the cell
            // the keys with nothing typed into it. The answer was
            // timed by the machine's clock and this by the test's, so
            // it's a minute on: no stall of the test passes that.
            opened.returns(again + Duration::from_secs(60));
            assert_eq!(opened.window.modes.mode, Mode::Cell, "Return gave no keys");
            for line in ["x", "y"] {
                opened.type_in(line);
                opened.press(KeyCode::Enter, KeyModifiers::NONE);
            }
            opened.until("got [x][y]");
        }
    }

    #[test]
    fn its_escape_read_just_after_a_cell_opens_sends_it_nothing_typed_on_and_escape_takes_the_keys()
    {
        // A paste made while the cell opened, and what's typed on from
        // it past the answer; or a paste just after the answer, then
        // the cell's Escape, Shift+Escape, pressed a moment late for
        // the cell he saw, and what he typed on for that cell.
        let paste = Event::Paste("p\nq\n".to_owned());
        for ahead in [true, false] {
            let (mut opened, now) = chose_the_mirror_long_ago();
            let (pasted, typed) = if ahead {
                (
                    now,
                    [KeyCode::Char('s'), KeyCode::Char('i'), KeyCode::Enter],
                )
            } else {
                (
                    now + Duration::from_millis(100),
                    [KeyCode::Esc, KeyCode::Char('i'), KeyCode::Enter],
                )
            };
            let hears_pasted = |opened: &mut Opened| {
                let pasted = Told::Terminal(paste.clone(), pasted);
                opened.window.hear(pasted).expect("it hears");
            };
            if ahead {
                hears_pasted(&mut opened);
            }
            opened.hears_joined("MIRROR", TWICE);
            if !ahead {
                hears_pasted(&mut opened);
            }
            for (nth, code) in (2..).zip(typed) {
                let held = match code {
                    KeyCode::Esc => KeyModifiers::SHIFT,
                    _ => KeyModifiers::NONE,
                };
                opened.struck_at(code, held, now + Duration::from_millis(100) * nth);
            }
            // None of it gave the cell the keys, though an i was
            // among it. A minute on, by the keys' clock, i does, and
            // the cell has what he types and nothing from before.
            assert_eq!(opened.window.modes.mode, Mode::Normal, "{typed:?}");
            opened.pressed_at(KeyCode::Char('i'), now + Duration::from_secs(60));
            opened.type_in("a");
            opened.press(KeyCode::Enter, KeyModifiers::NONE);
            opened.type_in("b");
            opened.press(KeyCode::Enter, KeyModifiers::NONE);
            opened.until("got [a][b]");
        }
        // Escape reaches no cell, nor do Ctrl+\ and Ctrl+N, so
        // they're heard whenever they're read, even on from a
        // Shift+Escape that came late: taken for nothing, what follows
        // would be typed into a cell he believes he took the keys from.
        let late = (KeyCode::Esc, KeyModifiers::SHIFT);
        let takes = (KeyCode::Esc, KeyModifiers::NONE);
        let first = (KeyCode::Char('\\'), KeyModifiers::CONTROL);
        let second = (KeyCode::Char('n'), KeyModifiers::CONTROL);
        for leaves in [&[takes][..], &[late, takes], &[late, first, second]] {
            let (mut opened, now) = chose_the_mirror_long_ago();
            opened.hears_joined("MIRROR", TWICE);
            for (nth, (code, modifiers)) in (1..).zip(leaves) {
                opened.struck_at(*code, *modifiers, now + Duration::from_millis(100) * nth);
            }
            shows_in_normal(&opened, "MIRROR");
        }
        // The two keys split by the node's answer take the keys too.
        let (mut opened, now) = chose_the_mirror_long_ago();
        opened.struck_at(first.0, first.1, now);
        opened.hears_joined("MIRROR", TWICE);
        opened.struck_at(second.0, second.1, now + Duration::from_millis(100));
        shows_in_normal(&opened, "MIRROR");
    }

    #[test]
    fn the_keys_that_leave_a_cell_both_read_before_it_opens_keep_the_keys_from_it() {
        let (mut opened, now) = chose_the_mirror_long_ago();
        opened.struck_at(KeyCode::Char('\\'), KeyModifiers::CONTROL, now);
        let then = now + Duration::from_millis(50);
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::CONTROL, then);
        opened.hears_joined("MIRROR", TWICE);
        shows_in_normal(&opened, "MIRROR");
        // What he types on is the window's, however long after.
        opened.pressed_at(KeyCode::Char('q'), now + Duration::from_secs(60));
        said_in_normal(&opened, "q does nothing \u{b7} :q closes");
        // Shift+Escape while it opens calls it off as Escape does: the
        // cell is left unopened, and a late answer swaps nothing in.
        for held in [KeyModifiers::NONE, KeyModifiers::SHIFT] {
            let (mut opened, now) = chose_the_mirror_long_ago();
            opened.struck_at(KeyCode::Esc, held, now);
            opened.hears_joined("MIRROR", TWICE);
            counts_in_normal(&opened, "W 1");
            assert_eq!(
                opened.window.cell.address, "GATE01",
                "the cell left unopened was swapped in"
            );
        }
    }

    #[test]
    fn a_note_of_the_counts_gives_way_once_they_change_and_no_other_note_does() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let hears = |opened: &mut Opened, address: &str, standing: &str| {
            let changed = json!({"changed": [says(address, "Trains Move", standing)]});
            let heard = Told::Node(Heard::Answer(changed));
            opened.window.hear(heard).expect("it hears");
        };
        hears(&mut opened, "MIRROR", "quiet");
        opened.leads('n');
        said_in_normal(&opened, "no other cell needs you");
        // A cell that only moves changes no count, and the note stays.
        hears(&mut opened, "MOVING", "moving");
        said_in_normal(&opened, "no other cell needs you");
        // The need moves from the cell shown to another in one answer:
        // as many need him, and the note is old all the same.
        hears(&mut opened, "GATE01", "needs-you");
        opened.type_in(" n");
        said_in_normal(&opened, "no other cell needs you");
        let moved = json!({"changed": [
            says("GATE01", "Trains Move", "quiet"),
            says("NEARBY", "Trains Move", "needs-you"),
        ]});
        let swapped = Told::Node(Heard::Answer(moved));
        opened.window.hear(swapped).expect("it hears");
        counts_in_normal(&opened, "W 1");
        hears(&mut opened, "NEARBY", "quiet");
        opened.type_in(" n");
        said_in_normal(&opened, "no other cell needs you");
        // The cell shown moving again changes nothing said there.
        hears(&mut opened, "GATE01", "moving");
        said_in_normal(&opened, "no other cell needs you");
        // The node gone silent is no count at all, and is said.
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        counts_in_normal(&opened, "the node isn't answering");
        opened.type_in(" n");
        said_in_normal(&opened, "no word on who needs you");
        // It answers, and one has come to need him: that's the news.
        hears(&mut opened, "NEARBY", "needs-you");
        counts_in_normal(&opened, "W 1");
        // While a command is typed the line says who needs him as
        // it does in Normal, and no command (Joel, 2026-12-11: "i
        // don't like how the needs you part of the bar changes
        // wheter i am in insert, normal or ex mode").
        opened.type_in(":");
        let line = &opened.rows()[13];
        assert!(line.ends_with("  W 1"), "{line:?}");
        hears(&mut opened, "LISTS1", "needs-you");
        let line = &opened.rows()[13];
        assert!(line.ends_with("  W 2"), "{line:?}");
        // A note that says nothing of the counts stays whatever they
        // do: that there's no cell to go back to.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(" b");
        hears(&mut opened, "LISTS1", "quiet");
        said_in_normal(&opened, "E23: No alternate file");
    }

    #[test]
    fn a_window_too_small_for_the_float_says_the_leader_s_verbs_whole_under_its_line() {
        // A window with no room for them even so says what it would
        // with no leader waiting, and not a line emptied for them.
        let mut narrow = opened_in("echo ready; sleep 30", (30, 9));
        narrow.until("ready");
        narrow.press(KeyCode::Esc, KeyModifiers::NONE);
        let rested = narrow.rows()[7].clone();
        let led = Instant::now();
        narrow.pressed_at(KeyCode::Char(' '), led);
        narrow
            .window
            .hear(Told::Woke(led + language::which_key()))
            .expect("it hears");
        assert_eq!(narrow.rows()[7], rested, "the line gave way to nothing");
        assert_eq!(narrow.rows()[8], "", "a part of the verbs was said");
        // With room for them all they're said whole on the row under
        // the line, which says what it did.
        for columns in [60, 50] {
            let mut opened = opened_in("echo ready; sleep 30", (columns, 9));
            opened.until("ready");
            opened.press(KeyCode::Esc, KeyModifiers::NONE);
            let led = Instant::now();
            opened.pressed_at(KeyCode::Char(' '), led);
            let verbs = "b back \u{b7} f find \u{b7} n next \u{b7} w close \u{b7} ? keys";
            let rested = opened.rows()[7].clone();
            assert_ne!(opened.rows()[8], verbs, "they were said at once");
            opened
                .window
                .hear(Told::Woke(led + language::which_key()))
                .expect("it hears");
            let rows = opened.rows();
            assert_eq!((&rows[7], rows[8].as_str()), (&rested, verbs));
            assert_eq!(rows[1..7], [""; 6], "a float was drawn with no room");
            // A verb ends it, and the row says what it did.
            opened.press(KeyCode::Char('b'), KeyModifiers::NONE);
            assert_eq!(opened.rows()[8], "E23: No alternate file");
        }
    }

    #[test]
    fn the_window_is_woken_at_the_time_it_asked_for_where_nothing_else_comes_first() {
        let (tell, told) = mpsc::channel();
        let soon = Instant::now() + Duration::from_millis(20);
        let woke = heard_next(&told, Some(soon));
        let Some(Told::Woke(at)) = woke else {
            panic!("it wasn't woken");
        };
        assert!(at >= soon, "it was woken early");
        // A time already come is said before what waits to be heard.
        tell.send(Told::Stop).expect("the window listens");
        let due = heard_next(&told, Some(Instant::now()));
        assert!(matches!(due, Some(Told::Woke(_))), "what waited came first");
        // What comes first is heard first, and with no time asked for
        // it waits for it; with nobody left to tell it, it's done.
        let later = Instant::now() + Duration::from_secs(60);
        let first = heard_next(&told, Some(later));
        assert!(matches!(first, Some(Told::Stop)), "it waited out its time");
        tell.send(Told::Deaf).expect("the window listens");
        let only = heard_next(&told, None);
        assert!(matches!(only, Some(Told::Deaf)), "it heard nothing");
        drop(tell);
        assert!(heard_next(&told, Some(later)).is_none(), "it waited on");
        assert!(heard_next(&told, None).is_none(), "it waited on nobody");
    }

    /// Says a key to the window as its terminal's reader does, for
    /// its loop to hear.
    fn strikes(opened: &Opened, code: KeyCode, modifiers: KeyModifiers) {
        let key = Event::Key(KeyEvent::new(code, modifiers));
        let struck = Told::Terminal(key, Instant::now());
        opened.window.tell.send(struck).expect("the window listens");
    }

    /// Says to the window that its terminal took the last frame.
    fn takes(opened: &Opened) {
        let took = Told::Took(Ok(()));
        opened.window.tell.send(took).expect("the window listens");
    }

    /// One turn of the window's loop, and how it ended there.
    fn turns(frames: &mut Frames, opened: &mut Opened) -> Option<Ended> {
        let mut shown = String::new();
        frames
            .turn(&mut opened.window, &opened.told, &mut shown)
            .expect("it hears")
    }

    #[test]
    fn no_frame_is_drawn_until_the_terminal_took_the_last_and_a_key_is_heard_meanwhile() {
        let mut opened = opened("sleep 30");
        let mut frames = Frames::first(&mut opened.window).expect("it draws");
        let first = opened.window.out.len();
        assert_ne!(first, 0, "no first frame was drawn");
        // Nothing in it is a colon, so one in a later frame is the
        // command line's own: the line over it names its mode in
        // capitals, which hold none.
        let colons = opened.window.out.iter().filter(|byte| **byte == b':');
        assert_eq!(colons.count(), 0, "the first frame holds a colon");
        // A terminal slow to take a frame holds no key behind it:
        // each is heard, and none drawn over a frame still untaken.
        strikes(&opened, KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(turns(&mut frames, &mut opened), None);
        strikes(&opened, KeyCode::Char(':'), KeyModifiers::NONE);
        assert_eq!(turns(&mut frames, &mut opened), None);
        assert_eq!(opened.rows()[8], ":", "a key wasn't heard");
        assert_eq!(
            opened.window.out.len(),
            first,
            "a frame was drawn over one the terminal hadn't taken"
        );
        // Taken, one frame shows all that was heard since.
        takes(&opened);
        assert_eq!(turns(&mut frames, &mut opened), None);
        let second = opened.window.out.len();
        let drawn = String::from_utf8_lossy(&opened.window.out[first..]).into_owned();
        assert!(drawn.contains(':'), "{drawn:?} doesn't show the keys");
        // That frame waits to be taken as the first did.
        strikes(&opened, KeyCode::Char('q'), KeyModifiers::NONE);
        assert_eq!(turns(&mut frames, &mut opened), None);
        assert_eq!(
            opened.window.out.len(),
            second,
            "a frame was drawn over the second untaken"
        );
        takes(&opened);
        assert_eq!(turns(&mut frames, &mut opened), None);
        let third = opened.window.out.len();
        assert!(third > second, "a key was never drawn");
        // And that a frame was taken is nothing to draw by itself.
        takes(&opened);
        assert_eq!(turns(&mut frames, &mut opened), None);
        assert_eq!(opened.window.out.len(), third, "a frame shows nothing new");
    }

    /// A window whose terminal takes each part of what it's handed
    /// only when the test says so, as the slowest would.
    struct Parked {
        window: Window<Handed>,
        told: Receiver<Told>,
        /// Each part the terminal was given, as it's given.
        parts: Receiver<Vec<u8>>,
        /// Says the terminal took the part it was given last.
        takes: Sender<()>,
        _asked: Receiver<Asked>,
    }

    /// A cell that fills its screen with digits, each another colour
    /// than the last, so a frame of it is several parts long.
    const COLOURED: &str = "i=0; while [ $i -lt 400 ]; do \
        printf '\\033[3%dm%d' $((i % 7 + 1)) $((i % 10)); i=$((i + 1)); done; \
        printf '\\033[0m end'; sleep 30";

    /// How a frame ends, and how a copy for his clipboard does.
    const FRAMES_END: &[u8] = b"\x1b[?2026l";
    const COPYS_END: &[u8] = b"\x1b\\";

    fn parked() -> (Parked, Closes) {
        let (tell, told) = mpsc::channel();
        let (gives, parts) = mpsc::channel();
        let (takes, answers) = mpsc::channel::<()>();
        let says = tell.clone();
        let hands = Handed::to(
            move |part| {
                // A test that has ended listens no more, and takes
                // nothing more.
                let _ = gives.send(part.to_vec());
                Ok(answers.recv().is_ok())
            },
            move |wrote| {
                let _ = says.send(Told::Took(wrote));
            },
        );
        let outs = (hands.frames, hands.asides);
        let opens = opens_on(COLOURED, Came::Named);
        let mut window = Window::open(outs, opens, (60, 9), (0, 0), tell).expect("a shell joins");
        let (asks, asked) = mpsc::channel();
        window.reads = asks.clone();
        window.asks = asks;
        // Nothing here reads which cell is looked at.
        window.looks = mpsc::channel().0;
        let mut parked = Parked {
            window,
            told,
            parts,
            takes,
            _asked: asked,
        };
        parked.until_quiet("end");
        (parked, hands.closes)
    }

    impl Parked {
        /// Hears the cell until the window reads `wanted` and the
        /// cell has said nothing more for a moment.
        fn until_quiet(&mut self, wanted: &str) {
            let started = Timed::start();
            loop {
                let frame = self.window.frame();
                let reads = (0..frame.rows).any(|row| frame.row_text(row).contains(wanted));
                match self.told.recv_timeout(Duration::from_millis(100)) {
                    Ok(told) => {
                        self.window.hear(told).expect("it hears");
                    }
                    Err(_) if reads => return,
                    Err(_) => {}
                }
                assert!(
                    started.within(PATIENCE),
                    "the window never read {wanted:?}: it {}",
                    started.said(PATIENCE)
                );
            }
        }

        fn strikes(&self, code: KeyCode, modifiers: KeyModifiers) {
            let key = Event::Key(KeyEvent::new(code, modifiers));
            let struck = Told::Terminal(key, Instant::now());
            self.window.tell.send(struck).expect("the window listens");
        }

        /// One turn of the window's loop, and how it ended there.
        fn turns(&mut self, frames: &mut Frames) -> Option<Ended> {
            let mut shown = String::new();
            frames
                .turn(&mut self.window, &self.told, &mut shown)
                .expect("it hears")
        }

        /// The next part the terminal is given.
        fn given(&self) -> Vec<u8> {
            handed::tests::given(&self.parts)
        }

        /// Says the terminal took the part it was given last.
        fn takes(&self) {
            self.takes.send(()).expect("the thread listens");
        }

        /// Takes each part the terminal is given until what it has
        /// taken ends as `ends`, and gives all of it.
        fn takes_until(&self, ends: &[u8]) -> Vec<u8> {
            let mut whole = Vec::new();
            while !whole.ends_with(ends) {
                whole.extend(self.given());
                self.takes();
            }
            whole
        }
    }

    #[test]
    fn one_frame_follows_a_frame_the_terminal_was_slow_to_take_and_shows_all_heard_since() {
        let (mut parked, _closes) = parked();
        let mut frames = Frames::first(&mut parked.window).expect("it draws");
        let first = parked.given();
        assert_eq!(first.len(), PART, "the frame is no longer than a part");
        // Two keys are heard while the terminal takes the first part.
        parked.strikes(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(parked.turns(&mut frames), None);
        parked.strikes(KeyCode::Char(':'), KeyModifiers::NONE);
        assert_eq!(parked.turns(&mut frames), None);
        parked.takes();
        parked.takes_until(FRAMES_END);
        // The window hears the frame was taken, and draws the next:
        // one frame, of all it heard, and none for each key.
        assert_eq!(parked.turns(&mut frames), None);
        let second = parked.takes_until(FRAMES_END);
        let second = String::from_utf8_lossy(&second);
        assert!(second.contains(':'), "{second:?} doesn't show the keys");
        assert_eq!(parked.turns(&mut frames), None);
        let quiet = Duration::from_millis(100);
        assert!(
            parked.parts.recv_timeout(quiet).is_err(),
            "a frame followed that shows nothing new"
        );
    }

    #[test]
    fn a_window_closed_under_a_frame_writes_what_he_yanked_and_no_more_of_the_frame() {
        let (mut parked, closes) = parked();
        let mut frames = Frames::first(&mut parked.window).expect("it draws");
        assert_eq!(parked.given().len(), PART, "the frame is one part long");
        // A line is yanked and the window closed, all while the
        // terminal takes the frame's first part.
        parked.strikes(KeyCode::Esc, KeyModifiers::NONE);
        parked.strikes(KeyCode::Char('V'), KeyModifiers::SHIFT);
        parked.strikes(KeyCode::Char('y'), KeyModifiers::NONE);
        assert_eq!(parked.turns(&mut frames), None);
        for letter in [':', 'q'] {
            parked.strikes(KeyCode::Char(letter), KeyModifiers::NONE);
        }
        parked.strikes(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(parked.turns(&mut frames), Some(Ended::Left));
        closes.cut();
        parked.takes();
        // What follows that part is his copy, whole, and nothing of
        // the frame: nobody is left to look at it.
        let copied = parked.takes_until(COPYS_END);
        let copied = String::from_utf8_lossy(&copied);
        assert!(
            copied.starts_with("\u{1b}]52;c;"),
            "{copied:?} is no copy for his clipboard"
        );
        closes.close();
        assert!(parked.parts.try_recv().is_err(), "more was written");
    }

    #[test]
    fn the_title_a_window_opens_with_goes_ahead_of_its_first_frame() {
        let (mut parked, _closes) = parked();
        parked.window.title_by_the_cell().expect("it's said");
        let _frames = Frames::first(&mut parked.window).expect("it draws");
        let title = parked.given();
        assert_eq!(
            String::from_utf8_lossy(&title),
            "\u{1b}]0;π - Gate on a Room - core.nix\u{7}",
            "the terminal wasn't given the cell's title first"
        );
        parked.takes();
        // The first frame asks for the mouse as it begins.
        let frame = parked.given();
        let begins = b"\x1b[?1003l\x1b[?1002l\x1b[?1000h\x1b[?1006h\x1b[?2026h";
        assert!(frame.starts_with(begins), "no frame followed it");
    }

    #[test]
    fn a_part_is_written_to_a_terminal_still_taken_and_none_to_one_given_back() {
        let mut out = Vec::new();
        let taken = AtomicBool::new(true);
        let wrote = part_while(&taken, &mut out, b"one").expect("it's written");
        assert!(wrote, "a part written was said not to be");
        taken.store(false, Ordering::SeqCst);
        let wrote = part_while(&taken, &mut out, b"two").expect("it's asked");
        assert!(!wrote, "a terminal given back was said written to");
        assert_eq!(out, b"one", "a terminal given back was written to");
    }

    #[test]
    fn a_terminal_that_couldn_t_be_written_a_frame_ends_the_window_saying_why() {
        let mut opened = opened("sleep 30");
        let mut frames = Frames::first(&mut opened.window).expect("it draws");
        let failed = Told::Took(Err(io::ErrorKind::BrokenPipe.into()));
        opened.window.tell.send(failed).expect("the window listens");
        let mut shown = String::new();
        let ended = frames.turn(&mut opened.window, &opened.told, &mut shown);
        assert_eq!(
            ended.expect_err("the window went on").kind(),
            io::ErrorKind::BrokenPipe
        );
    }

    /// Hears the node say cells changed, each mended into what's held.
    fn node_says(opened: &mut Opened, cells: &[Value]) {
        let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
        opened.window.hear(heard).expect("it hears");
    }

    /// Types a line on the command line and runs it, the keys the
    /// window's already.
    fn runs(opened: &mut Opened, line: &str) {
        opened.type_in(&format!(":{line}"));
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
    }

    /// Hears the node join the cell a command asked for, and holds the
    /// window to it with the keys still the window's.
    fn asked_for_and_shown(opened: &mut Opened, address: &str) {
        assert_eq!(opened.asked(), [format!("join {address}")]);
        let script = format!("echo at {address}; sleep 30");
        opened.hears_joined(address, &script);
        opened.until(&format!("at {address}"));
        shows_in_normal(opened, address);
    }

    /// Makes buffers of the cells at `addresses` by opening each with
    /// `:e`, in that order, after the gate the window opened on, and
    /// goes back to the gate, the first buffer.
    fn buffered(opened: &mut Opened, addresses: &[&str]) {
        for address in addresses {
            runs(opened, &format!("e {address}"));
            asked_for_and_shown(opened, address);
        }
        runs(opened, "b 1");
        asked_for_and_shown(opened, "GATE01");
    }

    #[test]
    fn bn_and_bp_go_round_the_buffers_by_number_and_keep_the_keys() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let more = [
            says("NEARBY", "lanes Are Woven", "quiet"),
            says("MOVING", "Busy Elsewhere", "moving"),
        ];
        node_says(&mut opened, &more);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The gate the window opened on is the one buffer: the node
        // holds three cells more, and none is one until he opens it.
        runs(&mut opened, "bn");
        said_in_normal(&opened, "no other buffer");
        assert_eq!(opened.asked(), [""; 0], "a cell that is no buffer");
        // The lanes and the mirror opened, in that order, are the
        // second and the third. Busy Elsewhere is never one, so it
        // is never gone to, though every list of cells holds it.
        buffered(&mut opened, &["NEARBY", "MIRROR"]);
        runs(&mut opened, "bn");
        said_in_normal(&opened, "opening lanes Are Woven");
        asked_for_and_shown(&mut opened, "NEARBY");
        runs(&mut opened, "bnext");
        asked_for_and_shown(&mut opened, "MIRROR");
        // Round the last to the first, and back round it.
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "GATE01");
        runs(&mut opened, "bp");
        asked_for_and_shown(&mut opened, "MIRROR");
        runs(&mut opened, "bN");
        asked_for_and_shown(&mut opened, "NEARBY");
        // The first and the last, wherever he is among them.
        runs(&mut opened, "bl");
        asked_for_and_shown(&mut opened, "MIRROR");
        runs(&mut opened, "bf");
        asked_for_and_shown(&mut opened, "GATE01");
        runs(&mut opened, "blast");
        asked_for_and_shown(&mut opened, "MIRROR");
        runs(&mut opened, "brewind");
        asked_for_and_shown(&mut opened, "GATE01");
        // His editor's own keys for the two go the same way.
        opened.type_in("]B");
        asked_for_and_shown(&mut opened, "MIRROR");
        opened.type_in("[B");
        asked_for_and_shown(&mut opened, "GATE01");
    }

    #[test]
    fn bn_run_again_goes_on_past_a_buffer_that_can_t_be_opened() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["NEARBY", "MIRROR"]);
        runs(&mut opened, "bn");
        assert_eq!(opened.asked(), ["join NEARBY"]);
        opened.hears_refused("NEARBY");
        // Run again with nothing else of his between, it goes on from
        // the lanes to the mirror, and from the mirror to none: the
        // gate is the cell shown, and the other two can't be opened.
        runs(&mut opened, "bn");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        opened.hears_refused("MIRROR");
        runs(&mut opened, "bn");
        assert_eq!(
            opened.asked(),
            [""; 0],
            "a cell refused was asked for again"
        );
        said_in_normal(&opened, "can't open any other buffer");
        // Once he does anything else, a scroll here, it's counted from
        // the cell shown again.
        let later = Instant::now() + Duration::from_secs(2);
        opened.struck_at(KeyCode::Char('e'), KeyModifiers::CONTROL, later);
        runs(&mut opened, "bn");
        assert_eq!(opened.asked(), ["join NEARBY"]);
    }

    /// A window on the gate with the keys its own, the node holding
    /// four cells: the mirror, which needs him, and three that have
    /// taken turns, the lanes last, the rooms before them and the gate
    /// before those, which isn't how their names would place them.
    fn among_turns() -> Opened {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let turns = [
            turned("GATE01", "Gate on a Room", "moving", 10),
            turned("ROOMS1", "Rooms Link to Rooms", "moving", 20),
            turned("NEARBY", "lanes Are Woven", "quiet", 30),
        ];
        node_says(&mut opened, &turns);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened
    }

    #[test]
    fn bn_goes_up_the_buffers_numbers_whatever_turn_a_cell_takes_and_bp_down_them() {
        let mut opened = among_turns();
        // Every list of cells has the mirror, the lanes, the rooms
        // and the gate. Opened as the rooms, the mirror and the
        // lanes, they are the second, third and fourth buffers after
        // the gate, and that is the order gone round.
        buffered(&mut opened, &["ROOMS1", "MIRROR", "NEARBY"]);
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "ROOMS1");
        // The gate he left takes a turn, which puts it second in the
        // lists of cells: a buffer keeps its number, so he goes on
        // to the mirror, the lanes and then the gate, each once.
        let later = [turned("GATE01", "Gate on a Room", "moving", 40)];
        node_says(&mut opened, &later);
        for next in ["MIRROR", "NEARBY", "GATE01"] {
            runs(&mut opened, "bn");
            asked_for_and_shown(&mut opened, next);
        }
        runs(&mut opened, "bp");
        asked_for_and_shown(&mut opened, "NEARBY");
        // His own keys for them go the same way.
        opened.type_in("[b");
        asked_for_and_shown(&mut opened, "MIRROR");
        opened.type_in("]b");
        asked_for_and_shown(&mut opened, "NEARBY");
    }

    #[test]
    fn a_buffer_whose_cell_the_node_let_go_is_gone_past_and_said_gone_by_its_number() {
        let mut opened = among_turns();
        buffered(&mut opened, &["MIRROR", "NEARBY", "ROOMS1"]);
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "MIRROR");
        // The lanes are the next by number; the node holds them no
        // more, so the next is the rooms.
        let gone = json!({"gone": ["cell:NEARBY"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "ROOMS1");
        // It stays a buffer under its number, which says what it
        // was and how long ago the node let it go. Its session's
        // log is on no disk of this machine, another session's is:
        // nothing says its record is read here.
        let folder = crate::wrote::Folder::of("gone-read");
        let wrote = [crate::wrote::typed("e1", "Weave the lanes")];
        folder.log("2026-12-09T10-00-00-000Z_ROOMS1.jsonl", None, &wrote);
        opened.window.logs = Some(folder.0.clone());
        runs(&mut opened, "b 3");
        notes(&opened, &["no cell: lanes Are Woven", "gone 1 min"]);
        assert_eq!(opened.asked(), [""; 0], "a cell the node let go");
        // With its log here, in a folder of pi's as pi keeps them,
        // it says how what was said in its session is read still.
        folder.log(
            "--src--/2026-12-09T10-00-00-000Z_NEARBY.jsonl",
            None,
            &wrote,
        );
        runs(&mut opened, "b 3");
        let reads = ":Record 3 reads it";
        notes(&opened, &["no cell: lanes Are Woven", "gone 1 min", reads]);
        // And is still his to take off the list, by its address.
        runs(&mut opened, "bd nearby");
        said_in_normal(&opened, "buffer 3 deleted");
        runs(&mut opened, "b 3");
        said_in_normal(&opened, "E86: Buffer 3 does not exist");
    }

    #[test]
    fn a_buffer_with_no_cell_says_what_its_session_was_for_in_the_room_its_row_leaves() {
        // What the node still says the lanes' session is for: its
        // quest's title, which is the buffer's name but for one
        // letter's case, then what the quest is about.
        let works = "Lanes Are Woven: the lanes of a room are woven two at a time, \
            the widest first, each named for its room";
        let asked_at = |columns: u16| {
            let mut opened = opened_in("echo ready; sleep 30", (columns, 15));
            opened.until("ready");
            let lanes = says("NEARBY", "lanes Are Woven", "quiet");
            node_says(&mut opened, std::slice::from_ref(&lanes));
            opened.press(KeyCode::Esc, KeyModifiers::NONE);
            buffered(&mut opened, &["NEARBY"]);
            let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:NEARBY"]})));
            opened.window.hear(gone).expect("it hears");
            let ended = json!([{"key": "session:NEARBY", "kind": "session",
                "state": "ended", "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z",
                "presence": {"worksOn": works}}]);
            let heard = Told::Reach(Answered::States(ended.as_array().cloned()));
            opened.window.hear(heard).expect("it hears");
            runs(&mut opened, "b 2");
            let note = opened.window.modes.note.clone().unwrap_or_default();
            (opened.starting("no cell:"), note)
        };
        // At his screen's width the row says all of it after why
        // there is no cell, the name said once.
        let (row, note) = asked_at(139);
        let about = "about: the lanes of a room are woven two at a time, the widest first, \
            each named for its room";
        assert_eq!(note, ["no cell: lanes Are Woven", "ended 12 min", about]);
        assert!(row.ends_with(about), "{row:?} at 139 squares");
        // At eighty it is cut at a whole word to the room the
        // name and the why leave, and neither gives way to it.
        let (row, note) = asked_at(80);
        let cut = "about: the lanes of a room are woven\u{2026}";
        assert_eq!(note, ["no cell: lanes Are Woven", "ended 12 min", cut]);
        assert!(row.ends_with(cut), "{row:?} at 80 squares");
        assert!(width(&row) <= 80, "{row:?} is wider than its row");
        // With no room to say enough of it, it isn't said.
        let (_, note) = asked_at(60);
        assert_eq!(note, ["no cell: lanes Are Woven", "ended 12 min"]);
    }

    #[test]
    fn a_buffer_the_node_holds_no_cell_for_is_listed_by_what_it_was_and_says_why() {
        let script = "echo ready; sleep 30";
        let (opens, state) = keeping("buffers-was", script, Came::Named);
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        let lanes = turned("NEARBY", "lanes Are Woven", "quiet", 30);
        node_says(&mut opened, std::slice::from_ref(&lanes));
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["MIRROR", "NEARBY"]);
        // The node lets the lanes go while the window watches: their
        // row keeps their name, and its end says how long ago.
        let let_go = |opened: &mut Opened| {
            let gone = json!({"gone": ["cell:NEARBY"]});
            let heard = Told::Node(Heard::Answer(gone));
            opened.window.hear(heard).expect("it hears");
        };
        let_go(&mut opened);
        runs(&mut opened, "ls");
        let row = row_of(&opened, "NEARBY");
        assert!(row.contains("3    lanes Are Woven"), "{row:?} isn't named");
        assert!(
            row.contains("gone 1 min  NEARBY"),
            "{row:?} doesn't say when"
        );
        opened.window.clock = || NOW + 2 * 3600;
        opened.type_in("j");
        let row = row_of(&opened, "NEARBY");
        assert!(row.contains("gone 2 h  NEARBY"), "{row:?} isn't as of now");
        // A node gone silent says nothing of what cells there are,
        // and one just back may only be yet to hear of its cell.
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        opened.type_in("k");
        let row = row_of(&opened, "NEARBY");
        assert!(row.contains("node silent  NEARBY"), "{row:?} says more");
        node_says(&mut opened, &[]);
        let row = row_of(&opened, "NEARBY");
        assert!(row.contains("node back 1 min  NEARBY"), "{row:?}");
        // Asked for then, it is waited for rather than refused.
        let waits = ["lanes Are Woven isn't up yet", "opens when it is"];
        runs(&mut opened, "b 3");
        notes(&opened, &waits);
        // So it is by a part of what it was called, and Return on
        // its row says the same, and asks the node nothing.
        runs(&mut opened, "b woven");
        notes(&opened, &waits);
        opened.type_in("G");
        let _looked = opened.asked();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        notes(&opened, &waits);
        assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
        // Once it has been back as long as its links take to form,
        // the cell is gone as it was.
        opened.window.clock = || NOW + 2 * 3600 + 300;
        opened.type_in("j");
        let row = row_of(&opened, "NEARBY");
        assert!(
            row.contains("gone 2 h  NEARBY"),
            "{row:?} waits on the node"
        );
        // Held again, it is a buffer hidden under the name it has
        // now, and gone again its row keeps that name. Up this long
        // after he asked for it, it is said and not opened.
        let renamed = turned("NEARBY", "lanes Are Rewoven", "quiet", 31);
        node_says(&mut opened, &[renamed]);
        notes(&opened, &["lanes Are Rewoven is up", ":b 3 opens it"]);
        let joins = |ask: &String| ask.starts_with("join");
        assert!(!opened.asked().iter().any(joins), "opened under him");
        let row = row_of(&opened, "NEARBY");
        assert!(row.contains("3 #h lanes Are Rewoven"), "{row:?} isn't back");
        assert!(!row.contains("gone"), "{row:?} is said gone still");
        drop(opened);
        // The realm's next window, whose node holds no such cell and
        // which watched nothing go, says what it was and how long
        // ago a window last saw it.
        let opens = Opens {
            last: state.last("home"),
            ..opens_on(script, Came::Named)
        };
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        opened.window.clock = || NOW + 5 * 3600 + 300;
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        let row = row_of(&opened, "NEARBY");
        // A row this narrow cuts the name to say both.
        assert!(row.contains("3    lanes Are"), "{row:?} isn't named");
        assert!(row.contains("last seen 3 h  NEARBY"), "{row:?}");
        // What it was called is all he has of it, so a part of that
        // name names it as its number does: to `:b`, which says why
        // it has no cell, to Tab, and to `:bd`, which takes it off.
        let _looked = opened.asked();
        runs(&mut opened, "b rewoven");
        notes(&opened, &["no cell: lanes Are Rewoven", "last seen 3 h"]);
        assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
        opened.type_in(":b rew");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b NEARBY", "lanes Are Rewoven \u{b7} 1 of 1");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "bd rewoven");
        notes(&opened, &["buffer 3 deleted"]);
    }

    #[test]
    fn a_buffer_follows_its_session_to_the_address_the_node_holds_it_under_now() {
        let mut opened = among_turns();
        buffered(&mut opened, &["MIRROR", "NEARBY"]);
        let hears = |opened: &mut Opened, said: Value| {
            opened
                .window
                .hear(Told::Node(Heard::Answer(said)))
                .expect("it hears");
        };
        // The lanes' session as the node holds it under another
        // address: a cell goes by its session's letters until its
        // quest names it, and is one cell to him all the while.
        let under = |address: &str| {
            let mut lanes = turned(address, "lanes Are Woven", "quiet", 31);
            lanes["id"] = json!("NEARBY");
            lanes
        };
        // The node lets the old address go and holds the session
        // under a new one: the buffer is that one, under its number,
        // and the cell before the one shown still.
        hears(&mut opened, json!({"gone": ["cell:NEARBY"]}));
        hears(&mut opened, json!({"changed": [under("LANES2")]}));
        runs(&mut opened, "ls");
        let row = row_of(&opened, "lanes Are Woven");
        assert!(row.contains("3 #h lanes Are Woven"), "{row:?} isn't it");
        assert!(row.ends_with("LANES2"), "{row:?} is at the old address");
        assert!(!row.contains("gone"), "{row:?} is said gone");
        // Its number opens it where it is now, the list left.
        runs(&mut opened, "b 3");
        let asked = opened.asked();
        assert_eq!(asked.last().map(String::as_str), Some("join LANES2"));
        opened.hears_joined("LANES2", "echo at LANES2; sleep 30");
        opened.until("at LANES2");
        shows_in_normal(&opened, "LANES2");
        // Named anew while it is the cell shown, the node holding
        // both for a moment: the window is on the same cell under
        // its new address once the old is let go, and joins nothing
        // again, the join it has being the session's.
        hears(&mut opened, json!({"changed": [under("WOVEN3")]}));
        assert_eq!(opened.window.cell.address, "LANES2", "it moved early");
        hears(&mut opened, json!({"gone": ["cell:LANES2"]}));
        assert_eq!(opened.window.cell.address, "WOVEN3");
        assert_eq!(opened.window.buffers.number("WOVEN3"), Some(3));
        assert_eq!(opened.window.buffers.number("LANES2"), None);
        let joins = |ask: &String| ask.starts_with("join");
        assert!(!opened.asked().iter().any(joins), "it was joined again");
        shows_in_normal(&opened, "WOVEN3");
    }

    #[test]
    fn what_he_saw_of_a_cell_and_where_he_was_follow_it_to_its_new_address() {
        let (opens, state) = keeping("follows", "echo ready; sleep 30", Came::Named);
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        let lanes = turned("NEARBY", "lanes Are Woven", "quiet", 30);
        node_says(&mut opened, std::slice::from_ref(&lanes));
        buffered(&mut opened, &["NEARBY"]);
        let join = opened.window.join;
        let hears = |opened: &mut Opened, said: Value| {
            let heard = Told::Node(Heard::Answer(said));
            opened.window.hear(heard).expect("it hears");
        };
        // The lanes take a new address and another turn while he is
        // on the gate: the turn he saw of them is the one seen of
        // the cell they are now, so the later one is news of it.
        let mut renamed = turned("LANES2", "lanes Are Woven", "quiet", 31);
        renamed["id"] = json!("NEARBY");
        hears(&mut opened, json!({"gone": ["cell:NEARBY"]}));
        hears(&mut opened, json!({"changed": [renamed]}));
        let turn = opened.window.order.turns.get("LANES2").cloned();
        let seen = &opened.window.seen;
        assert!(seen.changed("LANES2", turn.as_deref()), "seen of no cell");
        // The gate, where he was last, takes one while the keys are
        // the window's: the realm's next bare portal opens on it as
        // it is called now, and the join that holds his marks and
        // the places he jumped from is the one it was.
        assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
        let mut gate = says("GATE02", "Gate on a Room", "moving");
        gate["id"] = json!("s1");
        hears(&mut opened, json!({"changed": [gate]}));
        hears(&mut opened, json!({"gone": ["cell:GATE01"]}));
        assert_eq!(opened.window.cell.address, "GATE02");
        assert_eq!(kept_under(&state).as_deref(), Some("GATE02"));
        assert_eq!(opened.window.join, join, "it was joined anew");
    }

    #[test]
    fn a_buffer_asked_for_before_its_cell_is_up_opens_once_the_node_holds_it() {
        let mut opened = among_turns();
        buffered(&mut opened, &["MIRROR", "NEARBY"]);
        let hears = |opened: &mut Opened, heard: Heard| {
            opened.window.hear(Told::Node(heard)).expect("it hears");
        };
        // What a node started again says first: the cells it holds
        // now, and so none of those it has yet to hear of again.
        let holds = |cells: &[&Value]| Heard::Answer(json!({"records": cells}));
        let gate = turned("GATE01", "Gate on a Room", "moving", 10);
        let mirror = says("MIRROR", "The Mirror Builds", "needs-you");
        let lanes = turned("NEARBY", "lanes Are Woven", "quiet", 30);
        // The node is started again under the open window: it hangs
        // up, and answers again holding the gate alone, its other
        // sessions yet to come back to it. A buffer asked for then
        // is waited for, and the node is asked nothing.
        hears(&mut opened, Heard::Silent);
        hears(&mut opened, holds(&[&gate]));
        runs(&mut opened, "b 3");
        let waits = ["lanes Are Woven isn't up yet", "opens when it is"];
        notes(&opened, &waits);
        // The wait stands while the node is silent again and while
        // it holds no more; then it holds the rest, and the lanes
        // open unasked.
        hears(&mut opened, Heard::Silent);
        hears(&mut opened, holds(&[&gate]));
        notes(&opened, &waits);
        assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
        let _ = opened.gathers();
        hears(&mut opened, holds(&[&gate, &mirror, &lanes]));
        asked_for_and_shown(&mut opened, "NEARBY");
        // It came at no key of his then: no look is asked after.
        assert_eq!(opened.gathers(), 0, "a buffer come up asked of a look");
        // One he asks for and then goes from the cell he asked from
        // is said once it's up, and nothing moves under his hands.
        hears(&mut opened, holds(&[&gate, &lanes]));
        runs(&mut opened, "b 2");
        notes(
            &opened,
            &["The Mirror Builds isn't up yet", "opens when it is"],
        );
        runs(&mut opened, "b 1");
        asked_for_and_shown(&mut opened, "GATE01");
        hears(&mut opened, holds(&[&gate, &mirror, &lanes]));
        notes(&opened, &["The Mirror Builds is up", ":b 2 opens it"]);
        assert_eq!(opened.asked(), [""; 0], "it was opened under him");
        // Escape calls a wait off, as it cancels everywhere: up
        // after it, the buffer is opened by nothing but him. The
        // Escape that Shift sends on to the cell is the cell's.
        hears(&mut opened, holds(&[&gate, &lanes]));
        runs(&mut opened, "b 2");
        notes(
            &opened,
            &["The Mirror Builds isn't up yet", "opens when it is"],
        );
        // So is one pressed while the keys are the cell's, which
        // only gives Normal back.
        opened.press(KeyCode::Esc, KeyModifiers::SHIFT);
        opened.type_in("i");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let wanted = opened.window.buffers.wanted();
        assert_eq!(wanted, Some(("MIRROR", "GATE01")), "the cell's Escape");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        hears(&mut opened, holds(&[&gate, &mirror, &lanes]));
        assert_eq!(opened.asked(), [""; 0], "a wait called off opened it");
        // With none of the others up, the next buffer is waited
        // for as one named is.
        hears(&mut opened, holds(&[&gate]));
        opened.type_in("]b");
        notes(
            &opened,
            &["The Mirror Builds isn't up yet", "opens when it is"],
        );
        // Still not up once the node has been back five minutes,
        // it is waited for no more, and the line says why it has no
        // cell; up after that, it is opened by nothing but him.
        opened.window.clock = || NOW + 300;
        hears(&mut opened, holds(&[&gate]));
        notes(&opened, &["no cell: The Mirror Builds", "gone 5 min"]);
        hears(&mut opened, holds(&[&gate, &mirror]));
        notes(&opened, &["no cell: The Mirror Builds", "gone 5 min"]);
        assert_eq!(opened.asked(), [""; 0], "a wait given up opened it");
    }

    #[test]
    fn a_buffer_with_no_cell_says_its_session_ended_apart_from_a_machine_not_reached() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let lanes = says("NEARBY", "lanes Are Woven", "quiet");
        let rooms = says("ROOMS1", "Rooms Link", "quiet");
        node_says(&mut opened, &[lanes.clone(), rooms]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["NEARBY", "ROOMS1"]);
        assert_eq!(opened.states(), 0, "asked while each buffer has its cell");
        // The node lets both go: it's asked what became of them once.
        let gone = json!({"gone": ["cell:NEARBY", "cell:ROOMS1"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
        node_says(&mut opened, &[]);
        assert_eq!(opened.states(), 1, "asked once as their cells went");
        // One ended twelve minutes ago; the other's machine hasn't
        // been reached for three, which is no end.
        let since = (NOW - 180) * 1000;
        let says_states = |opened: &mut Opened, states: Option<Value>| {
            let states = states.and_then(|states| states.as_array().cloned());
            let heard = Told::Reach(Answered::States(states));
            opened.window.hear(heard).expect("it hears");
        };
        let states = json!([
            {"key": "session:NEARBY", "kind": "session", "state": "ended",
                "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z"},
            {"key": "session:ROOMS1", "kind": "session", "state": "unreachable",
                "machine": "room-7", "at": "2026-12-08T11:00:00.000Z",
                "presence": {"unreachableSince": since}},
            {"key": "session:GATE01", "kind": "session", "state": "busy"},
        ]);
        says_states(&mut opened, Some(states));
        runs(&mut opened, "ls");
        let row = row_of(&opened, "NEARBY");
        assert!(row.contains("ended 12 min  NEARBY"), "{row:?}");
        let row = row_of(&opened, "ROOMS1");
        assert!(row.contains("not reached 3 min  ROOMS1"), "{row:?}");
        assert_eq!(opened.states(), 0, "asked again within the minute");
        // Its number says which machine, since that says whether
        // it's one he expects away.
        runs(&mut opened, "b 3");
        notes(
            &opened,
            &["no cell: Rooms Link", "not reached 3 min on room-7"],
        );
        runs(&mut opened, "b 2");
        notes(&opened, &["no cell: lanes Are Woven", "ended 12 min"]);
        // A node that didn't say leaves what it last said, and one
        // just back from a silence that says a machine isn't
        // reached is taken at its word.
        says_states(&mut opened, None);
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        runs(&mut opened, "ls");
        assert_eq!(opened.states(), 0, "a silent node was asked");
        node_says(&mut opened, &[]);
        let row = row_of(&opened, "ROOMS1");
        assert!(row.contains("not reached 3 min  ROOMS1"), "{row:?}");
        // He comes to the list a minute on: it's asked again.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.window.clock = || NOW + 60;
        runs(&mut opened, "ls");
        assert_eq!(opened.states(), 1, "what it said is a minute old");
        // The machine is reached and its session lives: its row
        // says what it would had nothing been said of it.
        let lives = json!([{"key": "session:ROOMS1", "state": "idle", "machine": "room-7"}]);
        says_states(&mut opened, Some(lives));
        opened.type_in("j");
        let row = row_of(&opened, "ROOMS1");
        assert!(row.contains("node back 1 min  ROOMS1"), "{row:?}");
        // A cell held again has become nothing.
        node_says(&mut opened, &[lanes]);
        let row = row_of(&opened, "NEARBY");
        assert!(!row.contains("ended"), "{row:?} is said ended still");
    }

    #[test]
    fn a_buffer_whose_session_a_boot_ended_says_whether_the_node_brings_it_back() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let lanes = says("NEARBY", "lanes Are Woven", "quiet");
        let rooms = says("ROOMS1", "Rooms Link", "quiet");
        let mirror = says("MIRROR", "The Mirror Builds", "quiet");
        node_says(&mut opened, &[lanes.clone(), rooms, mirror]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["NEARBY", "ROOMS1", "MIRROR"]);
        // The node holds none of the three, and was never silent
        // under this window: no five minutes are given them.
        let gone = json!({"gone": ["cell:NEARBY", "cell:ROOMS1", "cell:MIRROR"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
        node_says(&mut opened, &[]);
        assert_eq!(opened.states(), 1, "asked once as their cells went");
        let says_states = |opened: &mut Opened, returning: [Value; 3]| {
            let ended = |address: &str, returning: &Value| {
                json!({"key": format!("session:{address}"), "kind": "session",
                    "state": "ended", "machine": "kestrel",
                    "at": "2026-12-08T11:48:00.000Z", "returning": returning})
            };
            let [lanes, rooms, mirror] = &returning;
            let states = vec![
                ended("NEARBY", lanes),
                ended("ROOMS1", rooms),
                ended("MIRROR", mirror),
            ];
            let heard = Told::Reach(Answered::States(Some(states)));
            opened.window.hear(heard).expect("it hears");
        };
        // The node says which it brings back: one waits, one was
        // refused until the machine next boots, one is let go.
        let later = "its start was refused for now, and it is asked again";
        let never = "its start was refused, and it isn't asked again until \
                     this machine restarts";
        let waits = json!({"state": "waits", "was": "h1", "why": later});
        let failed = json!({"state": "failed", "was": "h2", "why": never});
        let steers = "it runs\u{1b}[2J already";
        let let_go = json!({"state": "let-go", "was": "h3", "why": steers});
        says_states(&mut opened, [waits.clone(), failed.clone(), let_go]);
        runs(&mut opened, "ls");
        for row in [
            "waits to start  NEARBY",
            "not brought back  ROOMS1",
            "let go  MIRROR",
        ] {
            assert!(opened.rows().iter().any(|is| is.contains(row)), "{row}");
        }
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The lanes' log and the mirror's are on this machine: one
        // not brought back says how its record is read, and one
        // that's coming says what opens it and no more.
        let folder = crate::wrote::Folder::of("boot-ended-read");
        let wrote = [crate::wrote::typed("e1", "Weave the lanes")];
        for session in ["NEARBY", "MIRROR"] {
            let named = format!("2026-12-09T10-00-00-000Z_{session}.jsonl");
            folder.log(&named, None, &wrote);
        }
        opened.window.logs = Some(folder.0.clone());
        // One that's coming is waited for, with the node's why; one
        // that isn't says so, and is no wait.
        runs(&mut opened, "b 2");
        let coming = ["lanes Are Woven isn't up yet", later];
        notes(&opened, &coming);
        let wanted = Some(("NEARBY", "GATE01"));
        assert_eq!(opened.window.buffers.wanted(), wanted);
        runs(&mut opened, "b 3");
        let refused = format!("not brought back: {never}");
        notes(&opened, &["no cell: Rooms Link", &refused]);
        runs(&mut opened, "b 4");
        let ran = "let go: it runs [2J already";
        let let_go = ["no cell: The Mirror Builds", ran, ":Record 4 reads it"];
        notes(&opened, &let_go);
        assert_eq!(opened.window.buffers.wanted(), wanted, "another's refusal");
        // It's waited for as long as the node says it's coming,
        // past any five minutes, and the node is asked by the
        // minute while it says so.
        opened.states();
        opened.window.clock = || NOW + 360;
        node_says(&mut opened, &[]);
        assert_eq!(opened.window.buffers.wanted(), wanted, "given up");
        notes(&opened, &let_go);
        assert_eq!(opened.states(), 1, "what it says of a return is old");
        // The node gives it up: so does the window, and says why.
        says_states(&mut opened, [failed.clone(), failed.clone(), Value::Null]);
        notes(
            &opened,
            &["no cell: lanes Are Woven", &refused, ":Record 2 reads it"],
        );
        assert_eq!(opened.window.buffers.wanted(), None, "waited for still");
        // Asked of the machine and not here yet, it's coming still;
        // once held it's said by its number, so nothing moves
        // under his hands this long after he asked.
        let asked = json!({"state": "asked", "was": "h1"});
        says_states(&mut opened, [asked, failed, Value::Null]);
        runs(&mut opened, "ls");
        let row = "starting again  NEARBY";
        assert!(opened.rows().iter().any(|is| is.contains(row)), "{row}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "b 2");
        let begun = ["lanes Are Woven isn't up yet", "it is being started again"];
        notes(&opened, &begun);
        opened.asked();
        node_says(&mut opened, &[lanes]);
        notes(&opened, &["lanes Are Woven is up", ":b 2 opens it"]);
        assert_eq!(opened.asked(), [""; 0], "it was opened under him");
        // A silent node's last word is no word on what it does now.
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        runs(&mut opened, "b 3");
        notes(&opened, &["Rooms Link isn't up yet", "opens when it is"]);
    }

    #[test]
    fn from_a_buffer_the_node_let_go_bn_is_the_next_by_number_and_bp_the_one_before() {
        // The node lets the gate go while it is the cell shown: it is
        // the first buffer still, and the others are gone round from
        // its place.
        let let_go = |opened: &mut Opened| {
            buffered(opened, &["MIRROR", "NEARBY", "ROOMS1"]);
            let gone = json!({"gone": ["cell:GATE01"]});
            let heard = Told::Node(Heard::Answer(gone));
            opened.window.hear(heard).expect("it hears");
        };
        let mut opened = among_turns();
        let_go(&mut opened);
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "MIRROR");
        let mut opened = among_turns();
        let_go(&mut opened);
        runs(&mut opened, "bp");
        asked_for_and_shown(&mut opened, "ROOMS1");
    }

    #[test]
    fn a_cell_is_no_buffer_until_he_opens_it_and_is_one_from_then() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The lanes come to the node: a cell it holds, and no buffer.
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        runs(&mut opened, "bn");
        said_in_normal(&opened, "no other buffer");
        runs(&mut opened, "b nearby");
        said_in_normal(&opened, "E94: No matching buffer for nearby");
        assert_eq!(opened.asked(), [""; 0], "a cell that is no buffer");
        // Opened by the leader's n, the mirror is one, as a cell is
        // whichever key opens it; `:e` opens the lanes as another.
        opened.type_in(" n");
        asked_for_and_shown(&mut opened, "MIRROR");
        runs(&mut opened, "e nearby");
        asked_for_and_shown(&mut opened, "NEARBY");
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "GATE01");
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "MIRROR");
    }

    /// What the window has asked of new work since this was last
    /// read, each thing in a few words.
    fn sprouts_asked(opened: &Opened) -> Vec<String> {
        let said = |asked| match asked {
            Sprouting::Start(new, from) => {
                let within = new.place.unwrap_or_default();
                format!("start [{}] in [{within}] from {}", new.words, from.address)
            }
            Sprouting::Find(started) => format!("find {}", started.held),
            Sprouting::Places(typed, back) => format!("places [{typed}] back {back}"),
            Sprouting::Fit(typed) => format!("fit [{typed}]"),
        };
        opened.sprouted.try_iter().map(said).collect()
    }

    /// A start on this machine, present as `address` where the node
    /// said so.
    fn started(address: Option<&str>) -> Started {
        Started {
            machine: "kestrel".to_owned(),
            held: "fc4a5671".to_owned(),
            address: address.map(str::to_owned),
        }
    }

    /// Hears what became of work he said to start from the gate.
    fn hears_sprouted(opened: &mut Opened, started: Result<Started, Vec<String>>) {
        let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
        let asked = Sprout {
            words: "mend it".to_owned(),
            place: None,
        };
        let heard = Told::Reach(Answered::Sprouted(Box::new(gate), asked, None, started));
        opened.window.hear(heard).expect("it hears");
    }

    /// Hears what became of work he said to start from the gate in
    /// a zone that names none, asked in the reef in its place.
    fn hears_taken(opened: &mut Opened, started: Result<Started, Vec<String>>) {
        let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
        let asked = Sprout {
            words: "mend it".to_owned(),
            place: Some(" //shore/system/reef".to_owned()),
        };
        let took = Some("//system/reef".to_owned());
        let heard = Told::Reach(Answered::Sprouted(Box::new(gate), asked, took, started));
        opened.window.hear(heard).expect("it hears");
    }

    /// Hears the node refuse the hinge's mending for want of a
    /// repository to begin in, asked from the gate with `place`.
    fn hears_unplaced(opened: &mut Opened, place: Option<&str>) {
        let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
        let asked = Sprout {
            words: "mend the gate's hinge".to_owned(),
            place: place.map(str::to_owned),
        };
        let why = UNPLACED.map(str::to_owned).to_vec();
        let heard = Told::Reach(Answered::Sprouted(Box::new(gate), asked, None, Err(why)));
        opened.window.hear(heard).expect("it hears");
    }

    /// What the line says of work with nowhere to begin though a
    /// place was named for it.
    const UNPLACED: [&str; 2] = [
        "not sprouted: it needs a repository to work in",
        "a //zone or ~/folder before the words names one",
    ];

    #[test]
    fn a_sprout_with_nowhere_to_begin_starts_with_no_repository_and_a_bang_asks_where() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Sprout mend the gate's hinge");
        let unplaced = "start [mend the gate's hinge] in [] from GATE01";
        assert_eq!(sprouts_asked(&opened), [unplaced]);
        // The node has no repository to begin it in: it is asked
        // again with none, the line says so, and he is asked nothing.
        hears_unplaced(&mut opened, None);
        let unhoused = "start [mend the gate's hinge] in [none] from GATE01";
        assert_eq!(sprouts_asked(&opened), [unhoused]);
        let says = [
            "sprouting with no repository",
            "its cell opens once it's here",
        ];
        notes(&opened, &says);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // A second on, that note gives way to the count, which says
        // the same.
        let tick = opened.window.awaited.ticks().expect("it's counted on");
        opened.window.hear(Told::Woke(tick)).expect("it hears");
        let counted = "sprouting with no repository \u{b7} 1 s \u{b7} mend the gate's hinge";
        assert_eq!(under(&opened), counted);
        // Refused again for want of one, it is said and asked no more.
        hears_unplaced(&mut opened, Some("none"));
        notes(&opened, &UNPLACED);
        assert_eq!(sprouts_asked(&opened), [""; 0], "asked a third time");
        // A `!` has the line ask where before the node is asked,
        // with a prompt of its own and the work beside it.
        runs(&mut opened, "Sprout! mend the gate's hinge");
        assert_eq!(sprouts_asked(&opened), [""; 0], "the node was asked first");
        assert_eq!(opened.window.modes.mode, Mode::Command(String::new()));
        assert!(!in_normal(&opened), "a place being typed reads as Normal");
        let asks = [
            "it needs a place: a zone as //PATH, or none",
            "for: mend the gate's hinge",
            "Esc leaves it",
        ];
        notes(&opened, &asks);
        opened.type_in("~/src/reef");
        let rows = opened.rows();
        assert_eq!(
            (parted(&rows[13]).0, rows[14].as_str()),
            ("CMD", "in: ~/src/reef"),
            "the line over the place typed: {rows:?}"
        );
        let fits = sprouts_asked(&opened).len();
        assert_eq!(fits, 10, "each letter asks what fits the place");
        // Return starts the same work there, and nothing was typed
        // twice.
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let placed = "start [mend the gate's hinge] in [~/src/reef] from GATE01";
        assert_eq!(sprouts_asked(&opened), [placed]);
        notes(&opened, &["sprouting", "its cell opens once it's here"]);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // The next command line is a command's again.
        opened.type_in(":");
        assert_eq!(opened.rows()[14], ":", "the row under the line after");
    }

    #[test]
    fn tab_on_the_ask_finishes_the_place_from_those_the_node_lists() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Sprout! mend the gate's hinge");
        opened.type_in("co");
        // Each letter asks for the places that fit the line, which
        // are listed over it as they come, none of them written.
        assert_eq!(sprouts_asked(&opened), ["fit [c]", "fit [co]"]);
        let places = ["~/src/core", "~/src/core.nix"].map(str::to_owned).to_vec();
        let fit = Answered::Fit("co".to_owned(), Ok(places.clone()));
        opened.window.hear(Told::Reach(fit)).expect("it hears");
        let rows = opened.rows();
        assert_eq!(rows[10..12], ["    ~/src/core", "    ~/src/core.nix"]);
        assert_eq!(rows[14], "in: co", "listing them wrote one");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(sprouts_asked(&opened), ["places [co] back false"]);
        // The places come from the thread that asked the node, and
        // the first is written on the line with which of them it is.
        let found = Answered::Places("co".to_owned(), false, Ok(places));
        opened.window.hear(Told::Reach(found)).expect("it hears");
        notes(&opened, &["1 of 2", "for: mend the gate's hinge"]);
        // They're listed over the line, their words over the place
        // typed, and the line still says what the place is for,
        // which nothing else on the window does.
        let rows = opened.rows();
        assert_eq!(rows[10..12], ["    ~/src/core", "    ~/src/core.nix"]);
        let said = "1 of 2 \u{b7} for: mend the gate's hinge";
        assert_eq!(at_right(&rows[13]), said, "the list took the note");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(opened.rows()[14], "in: ~/src/core.nix");
        assert_eq!(sprouts_asked(&opened), [""; 0], "it asked the node again");
        // Return starts the work in the one written.
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let begun = "start [mend the gate's hinge] in [~/src/core.nix] from GATE01";
        assert_eq!(sprouts_asked(&opened), [begun]);
        // Places that come once the ask is over are nobody's.
        let late = Answered::Places(String::new(), false, Ok(vec!["//system".to_owned()]));
        opened.window.hear(Told::Reach(late)).expect("it hears");
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        notes(&opened, &["sprouting", "its cell opens once it's here"]);
    }

    #[test]
    fn a_sprout_with_nowhere_to_begin_takes_no_line_of_his_whatever_his_hands_are_on() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        node_says(
            &mut opened,
            &[says("ROOMS1", "Rooms Link to Rooms", "moving")],
        );
        // A place he named that the node takes for none is his to
        // mend: asking again would ask what he already answered.
        hears_unplaced(&mut opened, Some("reef"));
        notes(&opened, &UNPLACED);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // Any other refusal is said as the node said it.
        let refused = ["not sprouted", "kestrel is over its room"];
        hears_sprouted(&mut opened, Err(refused.map(str::to_owned).to_vec()));
        notes(&opened, &refused);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // While another cell is being opened it is asked again with
        // no repository all the same, and the line is not taken.
        let unhoused = "start [mend the gate's hinge] in [none] from GATE01";
        runs(&mut opened, "e ROOMS1");
        hears_unplaced(&mut opened, None);
        assert_eq!(sprouts_asked(&opened), [unhoused]);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        asked_for_and_shown(&mut opened, "ROOMS1");
        // So it is while a command of his is half typed, which
        // stays his.
        opened.type_in(":ls");
        hears_unplaced(&mut opened, None);
        assert_eq!(opened.window.modes.mode, Mode::Command("ls".to_owned()));
        assert_eq!(opened.rows()[14], ":ls");
        // And once the keys are the cell's again.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("i");
        hears_unplaced(&mut opened, None);
        assert_eq!(opened.window.modes.mode, Mode::Cell);
        let asked = sprouts_asked(&opened);
        let from = "start [mend the gate's hinge] in [none] from ROOMS1";
        assert_eq!(asked, [from, from], "each was asked again");
    }

    #[test]
    fn work_asked_in_another_zone_than_the_one_he_misnamed_says_both_first() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Started: which zone he named and which it was asked in
        // come before where it started.
        let took = "no zone is named //shore/system/reef: asked in //system/reef";
        hears_taken(&mut opened, Ok(started(Some("nearby"))));
        let says = [took, "sprouted on kestrel", "its cell opens once it's here"];
        notes(&opened, &says);
        // Refused: the same before the node's own words, since the
        // refusal is of the zone asked and not of the one he typed.
        hears_taken(&mut opened, Err(vec!["not sprouted".to_owned()]));
        notes(&opened, &[took, "not sprouted"]);
    }

    /// Hears which session the node says holds that start.
    fn hears_held_by(opened: &mut Opened, session: Option<&str>) {
        let holder = session.map(str::to_owned);
        let heard = Told::Reach(Answered::Held(started(None), holder));
        opened.window.hear(heard).expect("it hears");
    }

    #[test]
    fn sprout_starts_new_work_and_opens_its_cell_once_the_node_holds_it() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Sprout ++in=reef mend the gate's hinge");
        // Each letter of the place the line names asks what fits
        // it, as the prompt's does, and Return starts the work.
        let start = "start [mend the gate's hinge] in [reef] from GATE01";
        let asked = ["fit [r]", "fit [re]", "fit [ree]", "fit [reef]", start];
        assert_eq!(sprouts_asked(&opened), asked);
        notes(&opened, &["sprouting", "its cell opens once it's here"]);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // It started, and the node said the address its session is
        // present as: no hold is asked after, and nothing is opened
        // until the node holds that cell, whatever case it said.
        hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
        notes(
            &opened,
            &["sprouted on kestrel", "its cell opens once it's here"],
        );
        node_says(
            &mut opened,
            &[says("ROOMS1", "Rooms Link to Rooms", "moving")],
        );
        assert_eq!(opened.asked(), [""; 0], "another cell came");
        // The node's cells moved and none is of that address: the
        // session that holds the start is asked after as well, once.
        assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        asked_for_and_shown(&mut opened, "NEARBY");
        assert_eq!(sprouts_asked(&opened), [""; 0], "an address names it");
        // It came at no key of his, who may not be looking: nothing
        // is asked of what it points him at, so no look is told.
        assert_eq!(opened.gathers(), 0, "a sprout's cell asked of a look");
        // It is shown once: what the node says of it after opens
        // nothing again, though he has gone back to the gate.
        runs(&mut opened, "b 1");
        asked_for_and_shown(&mut opened, "GATE01");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
        assert_eq!(opened.asked(), [""; 0], "it was opened again");
    }

    #[test]
    fn work_asked_stays_said_with_how_long_it_has_been_on_its_way_until_it_is_answered_for() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "sprout mend it");
        notes(&opened, &["sprouting", "its cell opens once it's here"]);
        // A second on, the note that it was asked gives way to the
        // count, which is counted on each second from then.
        let second = Duration::from_secs(1);
        let first = opened.window.awaited.ticks().expect("it's counted on");
        let woken = opened.window.wakes().is_some_and(|at| at <= first);
        assert!(woken, "the window isn't woken to count on");
        opened.window.hear(Told::Woke(first)).expect("it hears");
        assert_eq!(under(&opened), "sprouting \u{b7} 1 s \u{b7} mend it");
        assert_eq!(opened.window.awaited.ticks(), Some(first + second));
        // A wake-up before its second has passed counts nothing on.
        let early = first + second / 2;
        opened.window.hear(Told::Woke(early)).expect("it hears");
        assert_eq!(under(&opened), "sprouting \u{b7} 1 s \u{b7} mend it");
        // No key of his takes it down, as one takes a note down.
        opened
            .window
            .hear(Told::Woke(first + second * 13))
            .expect("it hears");
        opened.type_in("jk");
        assert_eq!(under(&opened), "sprouting \u{b7} 14 s \u{b7} mend it");
        // Work asked behind it is counted with it, and a note of
        // another kind stands over the count while it stands.
        runs(&mut opened, "sprout mend it");
        opened
            .window
            .hear(Told::Woke(first + second * 14))
            .expect("it hears");
        let behind = "sprouting, 1 more after it \u{b7} 15 s \u{b7} mend it";
        assert_eq!(under(&opened), behind);
        hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
        notes(
            &opened,
            &["sprouted on kestrel", "its cell opens once it's here"],
        );
        // The one answered for is counted no more, and the other is
        // from when it was asked.
        opened.type_in("jk");
        assert_eq!(under(&opened), "sprouting \u{b7} 0 s \u{b7} mend it");
        // Once the last is answered for nothing is said or counted.
        let refused = ["not sprouted", "kestrel is over its room"];
        hears_sprouted(&mut opened, Err(refused.map(str::to_owned).to_vec()));
        notes(&opened, &refused);
        opened.type_in("jk");
        assert_eq!(under(&opened), "", "the row under the line after");
        assert_eq!(opened.window.awaited.ticks(), None, "still counted on");
    }

    #[test]
    fn a_sprout_whose_address_names_no_cell_is_found_by_the_session_that_holds_it() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "sprout mend it");
        sprouts_asked(&opened);
        // The node said an address: nothing more is asked of it until
        // its cells move with no cell of that address among them.
        hears_sprouted(&mut opened, Ok(started(Some("ELSEWHERE"))));
        assert_eq!(sprouts_asked(&opened), [""; 0], "asked with nothing moved");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
        assert_eq!(opened.asked(), [""; 0], "a cell was opened");
        // A session no cell here is yet holds it: the node is asked
        // no more as its cells move, and that session's cell is the
        // one once it's here, whatever address the node had said.
        let holder = Some("LATER1".to_owned());
        let heard = Told::Reach(Answered::Held(started(Some("ELSEWHERE")), holder));
        opened.window.hear(heard).expect("it hears");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
        assert_eq!(sprouts_asked(&opened), [""; 0], "asked, its session known");
        assert_eq!(opened.asked(), [""; 0], "a cell was opened");
        node_says(&mut opened, &[says("LATER1", "Mend It", "quiet")]);
        asked_for_and_shown(&mut opened, "LATER1");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        assert_eq!(sprouts_asked(&opened), [""; 0], "it was looked for still");
    }

    #[test]
    fn a_sprout_the_node_named_no_cell_for_is_found_by_the_session_that_holds_it() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "sprout mend it");
        assert_eq!(
            sprouts_asked(&opened),
            ["start [mend it] in [] from GATE01"]
        );
        // A node from before it said an address says the hold alone:
        // which session holds it is asked at once, and once.
        hears_sprouted(&mut opened, Ok(started(None)));
        assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        assert_eq!(sprouts_asked(&opened), [""; 0], "asked while it's asked");
        // None holds it yet, and the cells moved meanwhile: asked
        // again. None again, and nothing moved: not until they do.
        hears_held_by(&mut opened, None);
        assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
        hears_held_by(&mut opened, None);
        assert_eq!(sprouts_asked(&opened), [""; 0], "asked with nothing moved");
        assert_eq!(opened.asked(), [""; 0], "a cell was opened");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
        assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
        // The lanes' session holds it: that cell is the one.
        hears_held_by(&mut opened, Some("NEARBY"));
        asked_for_and_shown(&mut opened, "NEARBY");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        assert_eq!(sprouts_asked(&opened), [""; 0], "it was looked for still");
    }

    #[test]
    fn a_sprout_s_cell_is_said_and_not_opened_once_he_is_elsewhere_or_typing() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        node_says(
            &mut opened,
            &[says("ROOMS1", "Rooms Link to Rooms", "moving")],
        );
        // He gives the keys back to the cell before it is there:
        // what he types is the gate's, so nothing moves under it.
        runs(&mut opened, "Sprout mend it");
        hears_sprouted(&mut opened, Ok(started(Some("NEARBY"))));
        opened.type_in("i");
        assert_eq!(opened.window.modes.mode, Mode::Cell);
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        assert_eq!(opened.asked(), [""; 0], "it opened under his typing");
        notes(&opened, &["sprouted NEARBY", ":e NEARBY opens it"]);
        assert_eq!(opened.window.modes.mode, Mode::Cell);
        // He goes to another cell before it is there: while that one
        // is being opened no other is, and once he is there he is no
        // longer where he asked from.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Sprout mend the other");
        hears_sprouted(&mut opened, Ok(started(Some("LANES2"))));
        runs(&mut opened, "e ROOMS1");
        node_says(&mut opened, &[says("LANES2", "More Lanes", "quiet")]);
        notes(&opened, &["sprouted LANES2", ":e LANES2 opens it"]);
        asked_for_and_shown(&mut opened, "ROOMS1");
        hears_sprouted(&mut opened, Ok(started(Some("LANES4"))));
        node_says(&mut opened, &[says("LANES4", "Lanes Anew", "quiet")]);
        assert_eq!(opened.asked(), [""; 0], "it opened from another cell");
        notes(&opened, &["sprouted LANES4", ":e LANES4 opens it"]);
        assert_eq!(opened.window.cell.address, "ROOMS1");
        // A start refused is said as the node said it, and awaits
        // nothing.
        let refused = ["not sprouted", "kestrel is over its room"];
        hears_sprouted(&mut opened, Err(refused.map(str::to_owned).to_vec()));
        notes(&opened, &refused);
        node_says(&mut opened, &[says("LANES3", "Lanes Again", "quiet")]);
        assert_eq!(opened.asked(), [""; 0], "a refusal opened a cell");
        // Nothing is asked where he says no work.
        let starts = sprouts_asked(&opened).len();
        runs(&mut opened, "Sprout");
        assert_eq!((starts, sprouts_asked(&opened).len()), (2, 0));
    }

    #[test]
    fn a_sprout_s_cell_opens_under_no_selection_or_list_nor_where_he_is_in_it() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let joins = |opened: &Opened| {
            let asked = opened.asked();
            asked
                .iter()
                .filter(|asked| asked.starts_with("join"))
                .count()
        };
        // A selection standing would end under his hands.
        hears_sprouted(&mut opened, Ok(started(Some("LANES1"))));
        opened.type_in("v");
        node_says(&mut opened, &[says("LANES1", "The First Lanes", "quiet")]);
        assert_eq!(joins(&opened), 0, "it opened under a selection");
        notes(&opened, &["sprouted LANES1", ":e LANES1 opens it"]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Over a list the keys are the list's, where its row comes.
        hears_sprouted(&mut opened, Ok(started(Some("LANES2"))));
        runs(&mut opened, "Ex");
        node_says(&mut opened, &[says("LANES2", "More Lanes", "quiet")]);
        assert_eq!(joins(&opened), 0, "it opened under a list");
        runs(&mut opened, "q");
        assert_eq!(joins(&opened), 0, "it opened as the list closed");
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // A cell he opened himself before the node's command answered
        // is where he is: it is neither opened again nor said.
        node_says(&mut opened, &[says("LANES3", "Lanes Again", "quiet")]);
        runs(&mut opened, "e LANES3");
        asked_for_and_shown(&mut opened, "LANES3");
        hears_sprouted(&mut opened, Ok(started(Some("LANES3"))));
        assert_eq!(joins(&opened), 0, "the cell he is in was opened");
        notes(
            &opened,
            &["sprouted on kestrel", "its cell opens once it's here"],
        );
    }

    #[test]
    fn a_cell_the_leader_s_n_was_refused_is_no_place_bp_goes_on_from() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["NEARBY", "MIRROR"]);
        opened.type_in(" n");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        opened.hears_refused("MIRROR");
        // He is still on the gate, the first buffer, and the one
        // before it is round to the mirror, the last, refused or
        // not. Gone on from the mirror, it would be the lanes.
        runs(&mut opened, "bp");
        assert_eq!(opened.asked(), ["join MIRROR"]);
    }

    #[test]
    fn a_silent_node_is_said_where_b_and_e_find_none_so_called() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        for command in ["b", "e"] {
            runs(&mut opened, &format!("{command} zebra"));
            said_in_normal(&opened, "no word of the cells");
        }
        assert_eq!(opened.asked(), [""; 0], "a name no cell has asked");
        // Tab writes nothing where it finds none, with no note over
        // what's typed, and still writes one the node last told of.
        opened.type_in(":b zebra");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_alone(&opened, "b zebra");
        assert_eq!(at_right(&opened.rows()[13]), "the node isn't answering");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(":e mir");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 1");
    }

    #[test]
    fn a_bracket_and_b_pressed_again_go_on_past_a_buffer_that_can_t_be_opened() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["NEARBY", "MIRROR"]);
        opened.type_in("]b");
        assert_eq!(opened.asked(), ["join NEARBY"]);
        opened.hears_refused("NEARBY");
        // The bracket is no other key of his between the two: the
        // second goes on from the lanes to the mirror, as `:bn` run
        // again does.
        let later = Instant::now() + Duration::from_secs(2);
        opened.struck_at(KeyCode::Char(']'), KeyModifiers::NONE, later);
        opened.struck_at(KeyCode::Char('b'), KeyModifiers::NONE, later);
        assert_eq!(opened.asked(), ["join MIRROR"]);
        opened.hears_refused("MIRROR");
        // And the other bracket goes back from the mirror the same
        // way, round to none: both others are refused.
        let last = later + Duration::from_secs(2);
        opened.struck_at(KeyCode::Char('['), KeyModifiers::NONE, last);
        opened.struck_at(KeyCode::Char('b'), KeyModifiers::NONE, last);
        assert_eq!(
            opened.asked(),
            [""; 0],
            "a cell refused was asked for again"
        );
        said_in_normal(&opened, "can't open any other buffer");
    }

    /// A window with the keys its own, the node holding three cells
    /// more than the gate and the mirror: two whose names begin alike,
    /// and one whose name begins with a word the gate's ends with.
    fn among_lanes() -> Opened {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let more = [
            says("NEARBY", "lanes Are Woven", "quiet"),
            says("LANES2", "Lanes", "quiet"),
            says("ROOM07", "Room 7 Holds", "quiet"),
        ];
        node_says(&mut opened, &more);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened
    }

    #[test]
    fn e_opens_the_cell_at_an_address_or_the_one_cell_a_name_fits() {
        let mut opened = among_lanes();
        // An address, whatever its case, of a cell that is no buffer.
        runs(&mut opened, "e nearby");
        asked_for_and_shown(&mut opened, "NEARBY");
        // The one name that starts with what's said, though another
        // holds it further in: Gate on a Room does.
        runs(&mut opened, "e room");
        asked_for_and_shown(&mut opened, "ROOM07");
        runs(&mut opened, "e la");
        said_in_normal(&opened, "more than one cell matches la");
        // A part of a name that no other cell's name holds.
        runs(&mut opened, "e builds");
        asked_for_and_shown(&mut opened, "MIRROR");
        // A whole name, though another cell's name holds it too.
        runs(&mut opened, "e lanes");
        asked_for_and_shown(&mut opened, "LANES2");
        // The cell shown already is asked for no more.
        runs(&mut opened, "edit Lanes");
        assert_eq!(opened.asked(), [""; 0], "the cell shown was asked for");
        shows_in_normal(&opened, "LANES2");
        // A part that more than one name holds, and one that none does.
        runs(&mut opened, "e o");
        said_in_normal(&opened, "more than one cell matches o");
        runs(&mut opened, "e zebra");
        // Which ends, as the other does, by the command that lists
        // the cells there are.
        said_in_normal(&opened, "no cell matches zebra \u{b7} :Ex lists them");
        assert_eq!(
            opened.asked(),
            [""; 0],
            "a name that fits no one cell asked"
        );
        // And Vim's name for the file he was in before this one.
        runs(&mut opened, "e#");
        asked_for_and_shown(&mut opened, "MIRROR");
    }

    #[test]
    fn e_and_b_open_a_cell_by_the_address_its_session_began_as() {
        let mut opened = among_lanes();
        // A sprout's answer named the lanes by their session's own
        // address, the last eight of its id; they go by their
        // quest's now, and the name he was given opens them still.
        let mut lanes = says("LANES2", "Lanes", "quiet");
        lanes["id"] = json!("01a24bc5-d650-77bd-8eba-c0d0b4a7ded3");
        node_says(&mut opened, std::slice::from_ref(&lanes));
        runs(&mut opened, "b B4A7DED3");
        said_in_normal(&opened, "E94: No matching buffer for B4A7DED3");
        runs(&mut opened, "e b4a7ded3");
        asked_for_and_shown(&mut opened, "LANES2");
        // A buffer by then, it is `:b`'s by that name as well.
        runs(&mut opened, "e GATE01");
        asked_for_and_shown(&mut opened, "GATE01");
        runs(&mut opened, "b B4A7DED3");
        asked_for_and_shown(&mut opened, "LANES2");
        // No part of it names the cell, as no part of an address does.
        runs(&mut opened, "e GATE01");
        asked_for_and_shown(&mut opened, "GATE01");
        runs(&mut opened, "e b4a7ded");
        said_in_normal(&opened, "no cell matches b4a7ded \u{b7} :Ex lists them");
        // A cell that goes by that address now is the one it names.
        let twin = says("B4A7DED3", "A Quest So Called", "quiet");
        node_says(&mut opened, std::slice::from_ref(&twin));
        runs(&mut opened, "e b4a7ded3");
        asked_for_and_shown(&mut opened, "B4A7DED3");
    }

    #[test]
    fn b_opens_the_buffer_of_a_number_or_the_one_buffer_a_name_fits() {
        let mut opened = among_lanes();
        // The gate is the first buffer; the lanes, Lanes and the
        // room are the second, third and fourth. The mirror is a
        // cell the node holds and no buffer.
        buffered(&mut opened, &["NEARBY", "LANES2", "ROOM07"]);
        // A figure is a buffer's number: it opens no cell for having
        // it in its name, as Room 7 Holds does.
        runs(&mut opened, "b7");
        said_in_normal(&opened, "E86: Buffer 7 does not exist");
        assert_eq!(opened.asked(), [""; 0], "a figure asked for a cell");
        runs(&mut opened, "b 3");
        asked_for_and_shown(&mut opened, "LANES2");
        runs(&mut opened, "b2");
        asked_for_and_shown(&mut opened, "NEARBY");
        // The one name that starts with what's said, though another
        // holds it further in: Gate on a Room does.
        runs(&mut opened, "b room");
        asked_for_and_shown(&mut opened, "ROOM07");
        runs(&mut opened, "b la");
        notes(&opened, &["E93: More than one match for la"]);
        // A cell that is no buffer is none of `:b`'s to open.
        runs(&mut opened, "b builds");
        said_in_normal(&opened, "E94: No matching buffer for builds");
        runs(&mut opened, "b mirror");
        said_in_normal(&opened, "E94: No matching buffer for mirror");
        // A whole name, though another buffer's name holds it too.
        runs(&mut opened, "b lanes");
        asked_for_and_shown(&mut opened, "LANES2");
        // The buffer shown already is asked for no more.
        runs(&mut opened, "buffer Lanes");
        assert_eq!(opened.asked(), [""; 0], "the cell shown was asked for");
        shows_in_normal(&opened, "LANES2");
        runs(&mut opened, "b o");
        said_in_normal(&opened, "E93: More than one match for o");
        assert_eq!(
            opened.asked(),
            [""; 0],
            "a name that fits no one buffer asked"
        );
        // And Vim's name for the buffer he was in before this one.
        runs(&mut opened, "b#");
        asked_for_and_shown(&mut opened, "ROOM07");
    }

    /// A window on the rooms, the second of its two buffers, whose
    /// join ends with `code` once it's told to go on.
    fn on_rooms_that_end_with(code: u8) -> Opened {
        let mut opened = among_turns();
        buffered(&mut opened, &["ROOMS1"]);
        runs(&mut opened, "b 2");
        assert_eq!(opened.asked(), ["join ROOMS1"]);
        let script = format!("echo rooms again; read -r go; exit {code}");
        opened.hears_joined("ROOMS1", &script);
        opened.until("rooms again");
        opened
    }

    #[test]
    fn a_session_that_ends_leaves_the_window_on_another_buffer_and_stays_listed() {
        // As a session that ended ends its join, and as one let go.
        for code in [0, 3] {
            let mut opened = on_rooms_that_end_with(code);
            opened.window.joined.write(b"\n".to_vec());
            let (_, ended) = opened.until("opening Gate on a Room");
            assert_eq!(
                ended, None,
                "a session's end closed a window of two buffers"
            );
            assert!(
                opened.asked().contains(&"join GATE01".to_owned()),
                "the buffer shown before wasn't asked for"
            );
            opened.hears_joined("GATE01", "echo the gate again; sleep 30");
            opened.until("the gate again");
            assert_eq!(opened.window.cell.address, "GATE01");
            assert!(names_normal(&opened.rows()[13]), "{:?}", opened.rows()[13]);
            notes(&opened, &["Rooms Link to Rooms ended", ":bd 2 unlists it"]);
            // The one that ended is a buffer still, so its row says
            // what it was until he unlists it.
            assert_eq!(opened.window.buffers.number("ROOMS1"), Some(2));
        }
    }

    #[test]
    fn a_window_ends_as_its_join_did_where_no_other_buffer_opens_or_the_join_failed() {
        let went_with = |ended: Option<Ended>, code: i32| {
            assert!(
                matches!(ended, Some(Ended::Went { code: Some(ended), .. }) if ended == code),
                "the window didn't end as its join did: {ended:?}"
            );
        };
        // The node has nothing to join the other buffer by.
        let mut opened = on_rooms_that_end_with(0);
        opened.window.joined.write(b"\n".to_vec());
        opened.until("opening Gate on a Room");
        let refused = refuses(&opened, "GATE01");
        went_with(opened.window.hear(refused).expect("it hears"), 0);
        // The other buffer's session ends too: the one that ended
        // first is listed still, and isn't gone back to.
        let mut opened = on_rooms_that_end_with(0);
        opened.window.joined.write(b"\n".to_vec());
        opened.until("opening Gate on a Room");
        opened.asked();
        opened.hears_joined("GATE01", "echo the gate again; read -r go; exit 0");
        opened.until("the gate again");
        opened.window.joined.write(b"\n".to_vec());
        let (_, ended) = opened.until("what no cell says");
        went_with(ended, 0);
        assert_eq!(opened.asked(), [""; 0], "a buffer that ended was asked for");
        // Escape leaves the other buffer unopened.
        let mut opened = on_rooms_that_end_with(3);
        opened.window.joined.write(b"\n".to_vec());
        opened.until("opening Gate on a Room");
        went_with(opened.press(KeyCode::Esc, KeyModifiers::NONE), 3);
        // A join that failed says why on its screen, which the end
        // carries: no other buffer is shown over it.
        let mut opened = on_rooms_that_end_with(1);
        opened.window.joined.write(b"\n".to_vec());
        let (_, ended) = opened.until("what no cell says");
        went_with(ended, 1);
        assert_eq!(
            opened.asked(),
            [""; 0],
            "a failed join asked for another buffer"
        );
    }

    #[test]
    fn bd_takes_a_buffer_off_the_list_and_asks_the_node_nothing_of_its_cell() {
        let mut opened = among_turns();
        // The gate, the rooms and the mirror: one, two and three.
        buffered(&mut opened, &["ROOMS1", "MIRROR"]);
        runs(&mut opened, "bd 2");
        said_in_normal(&opened, "buffer 2 deleted");
        assert_eq!(opened.asked(), [""; 0], "a buffer unlisted asked");
        // Its number is no buffer's from then, and it is gone past.
        runs(&mut opened, "b 2");
        said_in_normal(&opened, "E86: Buffer 2 does not exist");
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "MIRROR");
        // By a name, of one that isn't shown.
        runs(&mut opened, "bdelete gate");
        said_in_normal(&opened, "buffer 1 deleted");
        assert_eq!(opened.asked(), [""; 0], "a buffer unlisted asked");
        // Its cell runs on, and opened again is a buffer with a
        // number none had before.
        runs(&mut opened, "e ROOMS1");
        asked_for_and_shown(&mut opened, "ROOMS1");
        runs(&mut opened, "b 4");
        assert_eq!(opened.asked(), [""; 0], "the cell shown was asked for");
        shows_in_normal(&opened, "ROOMS1");
        // What names no buffer, or more than one, unlists none.
        runs(&mut opened, "bd 9");
        notes(&opened, &["E86: Buffer 9 does not exist"]);
        runs(&mut opened, "bd zebra");
        said_in_normal(&opened, "E94: No matching buffer for zebra");
        runs(&mut opened, "bd lanes");
        said_in_normal(&opened, "E94: No matching buffer for lanes");
        runs(&mut opened, "bd o");
        notes(&opened, &["E93: More than one match for o"]);
        runs(&mut opened, "bp");
        asked_for_and_shown(&mut opened, "MIRROR");
    }

    #[test]
    fn bd_of_the_buffer_shown_shows_the_one_before_it_or_else_the_first_of_the_others() {
        let mut opened = among_turns();
        // The gate, shown, was come to from the mirror, the third.
        buffered(&mut opened, &["ROOMS1", "MIRROR"]);
        runs(&mut opened, "bd");
        asked_for_and_shown(&mut opened, "MIRROR");
        // The gate, shown before the mirror, is a buffer no more, so
        // the first of the others takes the mirror's place.
        runs(&mut opened, "bd");
        asked_for_and_shown(&mut opened, "ROOMS1");
        // With no other the cell stays shown, and is no buffer.
        runs(&mut opened, "bd");
        said_in_normal(&opened, "buffer 2 deleted");
        assert_eq!(
            opened.window.modes.note.as_deref().map(<[String]>::len),
            Some(2),
            "nothing beside it says no other is left to show"
        );
        shows_the_cell(&opened, "ROOMS1");
        runs(&mut opened, "bd");
        said_in_normal(&opened, "no buffer: Rooms Link to Rooms");
        runs(&mut opened, "bn");
        said_in_normal(&opened, "no other buffer");
        runs(&mut opened, "bf");
        said_in_normal(&opened, "no buffer");
        runs(&mut opened, "bl");
        said_in_normal(&opened, "no buffer");
        assert_eq!(opened.asked(), [""; 0], "no buffer asked for a cell");
    }

    /// Holds the window to the cell at `address`, whatever is said
    /// over it.
    fn shows_the_cell(opened: &Opened, address: &str) {
        assert_eq!(
            opened.window.cell.address, address,
            "another cell is the one shown"
        );
    }

    #[test]
    fn ctrl_and_caret_goes_to_the_cell_shown_before_and_after_a_count_to_that_buffer() {
        let mut opened = among_turns();
        // Where it opens none it stands on the cell and says so, a
        // selection ended as any note that stands there ends one.
        opened.type_in("v");
        opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
        said_in_normal(&opened, "E23: No alternate file");
        assert_eq!(opened.asked(), [""; 0], "back asked the node of no cell");
        runs(&mut opened, "e NEARBY");
        asked_for_and_shown(&mut opened, "NEARBY");
        runs(&mut opened, "e MIRROR");
        asked_for_and_shown(&mut opened, "MIRROR");
        // Each press is one of its own, read well after the last.
        let start = Instant::now();
        let after = |seconds: u64| start + Duration::from_secs(seconds);
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, after(2));
        asked_for_and_shown(&mut opened, "NEARBY");
        // A terminal that says the key as the 6 it is on says it so.
        opened.struck_at(KeyCode::Char('6'), KeyModifiers::CONTROL, after(4));
        asked_for_and_shown(&mut opened, "MIRROR");
        // After a count it is the buffer of that number, as `:b` is.
        opened.pressed_at(KeyCode::Char('1'), after(6));
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, after(6));
        asked_for_and_shown(&mut opened, "GATE01");
        opened.pressed_at(KeyCode::Char('7'), after(8));
        opened.struck_at(KeyCode::Char('6'), KeyModifiers::CONTROL, after(8));
        said_in_normal(&opened, "E92: Buffer 7 not found");
        assert_eq!(opened.asked(), [""; 0], "a number no buffer has asked");
        // And one that says the Shift the caret takes beside it.
        let both = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
        opened.struck_at(KeyCode::Char('^'), both, after(10));
        asked_for_and_shown(&mut opened, "MIRROR");
        // The number of the buffer shown, the third, stays on it, a
        // selection standing as it stood.
        opened.pressed_at(KeyCode::Char('v'), after(12));
        opened.pressed_at(KeyCode::Char('3'), after(12));
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, after(12));
        let selects = opened.window.modes.selects();
        assert!(selects.is_some(), "the buffer shown ended a selection");
        assert_eq!(opened.asked(), [""; 0], "the buffer shown was asked for");
    }

    /// Hears the node join the cell a key over a list asked for, and
    /// holds the window to it with the keys the window's. A list
    /// left tells the node too that no row of it is looked at.
    fn left_the_list_for(opened: &mut Opened, address: &str) {
        let asked = opened.asked();
        assert!(asked.contains(&format!("join {address}")), "{asked:?}");
        let script = format!("echo at {address}; sleep 30");
        opened.hears_joined(address, &script);
        opened.until(&format!("at {address}"));
        shows_in_normal(opened, address);
    }

    #[test]
    fn ctrl_and_caret_over_a_list_leaves_it_for_the_cell_before_and_stays_where_none_opens() {
        let mut opened = among_turns();
        // Each press is one of its own, read well after the last.
        let start = Instant::now() + Duration::from_secs(60);
        let after = |seconds: u64| start + Duration::from_secs(seconds);
        let caret = KeyCode::Char('^');
        let six = KeyCode::Char('6');
        let one_of_one = |opened: &Opened| lists(opened, "Buffers", "1 of 1");
        // With no cell shown before this one the list stays up and
        // says so, as his editor's stays under its error.
        runs(&mut opened, "ls");
        let _looked = opened.asked();
        opened.struck_at(caret, KeyModifiers::CONTROL, after(2));
        notes(&opened, &["E23: No alternate file"]);
        assert!(one_of_one(&opened), "{:?}", opened.rows());
        // So it does under a count no buffer has, and under a command
        // that opens none.
        opened.pressed_at(KeyCode::Char('7'), after(4));
        opened.struck_at(six, KeyModifiers::CONTROL, after(4));
        notes(&opened, &["E92: Buffer 7 not found"]);
        assert!(one_of_one(&opened), "{:?}", opened.rows());
        runs(&mut opened, "bn");
        notes(&opened, &["no other buffer", ":e opens a cell"]);
        assert!(one_of_one(&opened), "{:?}", opened.rows());
        assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
        let joins = |ask: &String| ask.starts_with("join");
        assert!(!opened.asked().iter().any(joins), "a cell was asked for");
        // The number of the buffer shown leaves the list for it.
        opened.pressed_at(KeyCode::Char('1'), after(6));
        opened.struck_at(caret, KeyModifiers::CONTROL, after(6));
        shows_in_normal(&opened, "GATE01");
        assert!(!one_of_one(&opened), "the list floats still");
        assert!(!opened.asked().iter().any(joins), "a cell was asked for");
        // With a cell shown before, the key leaves the list for it.
        runs(&mut opened, "e NEARBY");
        asked_for_and_shown(&mut opened, "NEARBY");
        runs(&mut opened, "ls");
        let _looked = opened.asked();
        opened.struck_at(caret, KeyModifiers::CONTROL, after(8));
        left_the_list_for(&mut opened, "GATE01");
        assert!(
            !lists(&opened, "Buffers", "2 of 2"),
            "the list floats still"
        );
        // Over the list of every cell too, where after a count it is
        // the buffer of that number.
        runs(&mut opened, "Ex");
        let _looked = opened.asked();
        opened.pressed_at(KeyCode::Char('2'), after(10));
        opened.struck_at(six, KeyModifiers::CONTROL, after(10));
        left_the_list_for(&mut opened, "NEARBY");
    }

    /// Holds the command line to what's written on it with no menu
    /// over it. A note made as a command is typed is said nowhere:
    /// the row under the line is what's typed, and the line's right
    /// is what it is in Normal.
    fn written_alone(opened: &Opened, written: &str) {
        let rows = opened.rows();
        let (line, under) = (&rows[13], &rows[14]);
        let menu = opened.window.modes.suggested();
        assert_eq!(*under, format!(":{written}"), "what's written");
        assert!(menu.is_none(), "{line:?} lies under {menu:?}");
    }

    /// Holds the command line to what's written on it and the menu
    /// over it to the row chosen of those offered, which `said`
    /// names with its place among them, as `Lanes · 1 of 2`.
    fn written_and_said(opened: &Opened, written: &str, said: &str) {
        let under = under(opened);
        assert_eq!(under, format!(":{written}"), "what's written");
        let (name, place) = said.rsplit_once(" \u{b7} ").unwrap_or(("", said));
        let counted = place.split_once(" of ").and_then(|(nth, many)| {
            Some((nth.parse::<usize>().ok()?, many.parse::<usize>().ok()?))
        });
        let menu = opened.window.modes.suggested();
        let (nth, many) = counted.expect("a place among those offered");
        let menu = menu.expect("a menu over the line");
        let chosen = menu.chosen.map(|at| (at + 1, menu.rows[at].about.as_str()));
        assert_eq!(
            (chosen, menu.rows.len()),
            (Some((nth, name)), many),
            "the row chosen over :{written}"
        );
    }

    #[test]
    fn the_menu_stands_over_the_word_at_the_caret_whatever_is_typed_after_it() {
        let mut opened = among_lanes();
        opened.type_in(":e LA x");
        opened.press(KeyCode::Left, KeyModifiers::NONE);
        opened.press(KeyCode::Left, KeyModifiers::NONE);
        // Tab finishes the word the caret stands after, and its
        // rows stand over that word as they do at a line's end.
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        let frame = opened.window.frame();
        assert_eq!(frame.row_text(14), ":e LANES2 x");
        let caret = frame.caret.expect("a caret");
        assert_eq!((caret.column, caret.row), (9, 14), "not after the word");
        let over = ["   LANES2  Lanes", "   NEARBY  lanes Are Woven"];
        assert_eq!(opened.rows()[10..12], over, "not over the word");
    }

    #[test]
    fn what_could_finish_a_command_is_listed_over_the_line_which_says_what_normal_says() {
        let mut opened = among_lanes();
        let cell = opened.rows()[9..13].to_vec();
        // Nothing typed lists nothing, as his editor's line doesn't,
        // and the line's right names no command: it says what it
        // says in Normal.
        opened.type_in(":");
        let rows = opened.rows();
        assert_eq!(rows[9..13], cell[..], "an empty line listed something");
        assert_eq!(sides(&rows[13]), ("CMD", "W 1"));
        // A name being typed lists what it could be over the line,
        // a step of shade round the words, and the line under them
        // says what it says in Normal.
        opened.type_in("bu");
        let rows = opened.rows();
        let listed = ["", "  buffer   opens", "  buffers  lists", ""];
        assert_eq!(rows[9..13], listed);
        assert_eq!(sides(&rows[13]), ("CMD", "W 1"));
        assert_eq!(rows[14], ":bu");
        // A key of the menu's writes a row on the line and lights it.
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        let frame = opened.window.frame();
        let style = |row: u16| frame.get(1, row).style;
        assert_eq!(frame.row_text(14), ":buffer");
        assert_eq!(frame.row_text(10), listed[1], "the rows moved");
        assert_ne!(style(10), style(11), "the row written isn't lit");
        assert_eq!(style(11), style(12), "a row not written is lit");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(opened.rows()[9..13], cell[..], "the menu outlived the line");
        // The cells a command takes are listed as their name is
        // typed, over where one is written, and none is written.
        opened.type_in(":e LA");
        let rows = opened.rows();
        let cells = ["   LANES2  Lanes", "   NEARBY  lanes Are Woven"];
        assert_eq!(rows[10..12], cells, "not listed as typed");
        assert_eq!(rows[14], ":e LA");
        // A name none of them fits lists nothing, and says nothing.
        opened.type_in("zz");
        let rows = opened.rows();
        assert_eq!(rows[9..13], cell[..], "none fits and something is listed");
        assert_eq!(sides(&rows[13]).0, "CMD");
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        assert_eq!(opened.rows()[10..12], cells, "not listed again");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        let rows = opened.rows();
        assert_eq!(rows[10..12], cells);
        assert_eq!(rows[14], ":e LANES2");
        assert_eq!(sides(&rows[13]), ("CMD", "W 1"));
    }

    #[test]
    fn the_caret_on_the_line_stands_where_a_key_moved_it_and_the_list_waits_for_its_end() {
        let mut opened = among_lanes();
        let cell = opened.rows()[9..13].to_vec();
        let at = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a caret");
            (caret.column, caret.row, caret.shape)
        };
        opened.type_in(":bu");
        assert_eq!(at(&opened), (3, 14, Shape::Bar));
        // Left takes it into the line, which reads whole under it,
        // and nothing is listed for a line's middle.
        opened.press(KeyCode::Left, KeyModifiers::NONE);
        assert_eq!(at(&opened), (2, 14, Shape::Bar));
        let rows = opened.rows();
        assert_eq!(rows[14], ":bu");
        assert_eq!(rows[9..13], cell[..], "listed for the line's middle");
        // A letter goes in where it stands, and what follows stays.
        opened.type_in("x");
        assert_eq!(opened.rows()[14], ":bxu");
        assert_eq!(at(&opened), (3, 14, Shape::Bar));
        // At the line's end again, what could finish it is listed.
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        opened.press(KeyCode::End, KeyModifiers::NONE);
        let rows = opened.rows();
        let listed = ["", "  buffer   opens", "  buffers  lists", ""];
        assert_eq!(rows[9..13], listed);
        assert_eq!(at(&opened), (3, 14, Shape::Bar));
    }

    #[test]
    fn the_finder_s_float_is_laid_over_the_rows_the_cell_has_and_no_fewer() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let shade = Color::AnsiValue(1);
        opened.window.theme = Theme::of(&[("sunken", shade)], &[]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        // Thirteen rows are the cell's: four fifths of them, ten,
        // are the float's, in their middle.
        let frame = opened.window.frame();
        let shaded: Vec<u16> = (0..frame.rows)
            .filter(|row| frame.get(30, *row).style.ground == shade)
            .collect();
        assert_eq!(shaded, (1..=10).collect::<Vec<u16>>());
    }

    #[test]
    fn tab_after_e_writes_each_cell_that_could_be_meant_and_return_opens_the_one_written() {
        let mut opened = among_lanes();
        // The cells whose names hold what's typed, as the list has
        // them, which is by name where none says a turn, each written
        // by its address with its name at the line's right.
        opened.type_in(":e LA");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 2");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 2");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 2");
        opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
        written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 2");
        assert_eq!(opened.asked(), [""; 0], "going through the cells asked");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        asked_for_and_shown(&mut opened, "NEARBY");
        // An address begun is finished, whatever its case, and back
        // from what's typed is the last that fits.
        opened.type_in(":e mir");
        opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
        written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 1");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // With nothing said every cell could be meant, the one shown
        // among them, a buffer or not, as the list has them: the one
        // that needs him first, and back from nothing the last by
        // name.
        opened.type_in(":e ");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 5");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(":e ");
        opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
        written_and_said(&opened, "e ROOM07", "Room 7 Holds \u{b7} 5 of 5");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // What no cell fits lists nothing, and the line is left as
        // typed.
        opened.type_in(":e zebra");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_alone(&opened, "e zebra");
        // That nothing fits is said nowhere while it's typed, and a
        // letter more changes nothing: the line's right is the
        // counts' throughout, as in Normal.
        let line = &opened.rows()[13];
        assert!(line.ends_with("  W 1"), "{line:?}");
        opened.type_in("s");
        written_alone(&opened, "e zebras");
        let line = &opened.rows()[13];
        assert!(line.ends_with("  W 1"), "{line:?}");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // An address is begun from its start: letters from inside one
        // are no part of a name.
        opened.type_in(":e ate0");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_alone(&opened, "e ate0");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // An address begun fits its cell though no name holds it.
        opened.type_in(":e nea");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 1 of 1");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // A cell whose address starts with what's typed comes before
        // one whose name holds it, so Tab's first is the cell Return
        // alone would open.
        opened.type_in(":e room");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e ROOM07", "Room 7 Holds \u{b7} 1 of 2");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e GATE01", "Gate on a Room \u{b7} 2 of 2");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // And the cell at an address comes before one whose name
        // holds that address, though by name it's the later.
        node_says(&mut opened, &[says("HEIR01", "Heir of LANES2", "quiet")]);
        opened.type_in(":e lanes2");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 2");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Then a name that starts with what's typed, and last one
        // that holds it further in, though by name that's the first.
        opened.type_in(":e lanes");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e HEIR01", "Heir of LANES2 \u{b7} 3 of 3");
    }

    #[test]
    fn tab_after_b_and_bd_goes_through_the_buffers_alone_by_their_numbers() {
        let mut opened = among_turns();
        // The gate, the rooms and the mirror: one, two and three.
        // Every list of cells has the mirror first and the gate last.
        buffered(&mut opened, &["ROOMS1", "MIRROR"]);
        opened.type_in(":b ");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b GATE01", "Gate on a Room \u{b7} 1 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b ROOMS1", "Rooms Link to Rooms \u{b7} 2 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b MIRROR", "The Mirror Builds \u{b7} 3 of 3");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // With a word said, the buffer whose address starts with it,
        // then those whose names hold it, by number.
        opened.type_in(":b ro");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b ROOMS1", "Rooms Link to Rooms \u{b7} 1 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b GATE01", "Gate on a Room \u{b7} 2 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "b MIRROR", "The Mirror Builds \u{b7} 3 of 3");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The lanes are a cell and no buffer, so no Tab writes them.
        opened.type_in(":b nea");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_alone(&opened, "b nea");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // `:bd` is given the same, and Return unlists the one written.
        opened.type_in(":bd ");
        opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
        written_and_said(&opened, "bd MIRROR", "The Mirror Builds \u{b7} 3 of 3");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        said_in_normal(&opened, "buffer 3 deleted");
        assert_eq!(opened.asked(), [""; 0], "a buffer unlisted asked");
    }

    /// Whether a row of the window names the list at `title` with
    /// `count` at its right.
    /// The addresses a file of buffers lists, a line each, with
    /// nothing of what each was, which is of the moment it was kept.
    fn listed_in(kept: &std::path::Path) -> String {
        let kept = std::fs::read_to_string(kept).unwrap_or_default();
        let addresses = kept.lines().filter_map(|line| line.split('\t').next());
        addresses.flat_map(|address| [address, "\n"]).collect()
    }

    fn lists(opened: &Opened, title: &str, count: &str) -> bool {
        opened.rows().iter().any(|row| {
            let row = row.trim();
            row.starts_with(&format!("{title} ")) && row.ends_with(count)
        })
    }

    /// The row over the window's line that holds `name`, or nothing.
    fn row_of(opened: &Opened, name: &str) -> String {
        let rows = opened.rows();
        let over = &rows[..rows.len().saturating_sub(2)];
        let found = over.iter().find(|row| row.contains(name));
        found.cloned().unwrap_or_default()
    }

    #[test]
    fn ls_floats_the_list_of_buffers_with_the_keys_its_own_and_the_choice_on_the_one_shown() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
        // The gate he opened the window on is the one buffer, and is
        // said as his editor says the one shown: its number, then
        // `%a`. The mirror is a cell the node holds and no buffer.
        let rows = opened.rows();
        assert!(lists(&opened, "Buffers", "1 of 1"), "no buffers: {rows:?}");
        let gate = row_of(&opened, "Gate on a Room");
        let numbered = " 1 %a Gate on a Room";
        assert!(gate.contains(numbered), "{gate:?} doesn't number the gate");
        assert_eq!(row_of(&opened, "The Mirror Builds"), "", "a cell listed");
        assert_eq!(opened.asked(), ["look GATE01"]);
        // Return there, the key that gets him past his editor's list,
        // puts the list away and leaves the keys the window's: what he
        // types next is a command, and the cell is sent none of it.
        let read = Instant::now() + Duration::from_secs(2);
        opened.returns(read);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        // The list gone, the session it looked at is watched no more.
        let away = ["look away"];
        assert_eq!(opened.asked(), away, "Return past the list asked");
        // His editor's other names for the command list them too.
        for names in ["buffers", "files"] {
            runs(&mut opened, names);
            assert!(lists(&opened, "Buffers", "1 of 1"), ":{names} lists none");
        }
    }

    #[test]
    fn explore_floats_the_list_of_every_cell_and_return_on_one_makes_it_a_buffer() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Ex");
        assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
        assert!(lists(&opened, "Cells", "2 of 2"), "{:?}", opened.rows());
        // No cell is said by a number there: a buffer's is `:ls`'s.
        let gate = row_of(&opened, "Gate on a Room");
        assert!(!gate.contains("%a"), "{gate:?} numbers a cell");
        // The mirror needs him and so is listed first; the choice is
        // on the gate, the cell shown, a row below it.
        assert_eq!(opened.asked(), ["look GATE01"]);
        // Going through the cells makes none a buffer: with the
        // choice on the mirror, `:ls` over the list still has one.
        opened.type_in("k");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
        // `:Explore` over that list is the cells again, and Return
        // on the mirror opens it.
        runs(&mut opened, "Explore");
        opened.type_in("k");
        let _looked = opened.asked();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        // So it is the second buffer and the one shown, and the gate
        // is the one before it, said as his editor says them.
        let later = Instant::now() + Duration::from_secs(2);
        opened.struck_at(KeyCode::Esc, KeyModifiers::NONE, later);
        opened.pressed_at(KeyCode::Char(':'), later);
        opened.pressed_at(KeyCode::Char('l'), later);
        opened.pressed_at(KeyCode::Char('s'), later);
        opened.returns(later);
        assert!(lists(&opened, "Buffers", "2 of 2"), "{:?}", opened.rows());
        let gate = row_of(&opened, "Gate on a Room");
        assert!(gate.contains("1 #h"), "{gate:?} isn't the one before");
        let mirror = row_of(&opened, "The Mirror Builds");
        assert!(mirror.contains("2 %a"), "{mirror:?} isn't the one shown");
        // What's typed over the list narrows it, as it does any, and
        // `:bd` over it leaves the list up with one buffer fewer.
        opened.pressed_at(KeyCode::Char('/'), later);
        opened.pressed_at(KeyCode::Char('g'), later);
        opened.pressed_at(KeyCode::Char('a'), later);
        assert_eq!(row_of(&opened, "The Mirror Builds"), "", "not narrowed");
        opened.struck_at(KeyCode::Char('u'), KeyModifiers::CONTROL, later);
        opened.pressed_at(KeyCode::Esc, later);
        opened.pressed_at(KeyCode::Char(':'), later);
        opened.pressed_at(KeyCode::Char('b'), later);
        opened.pressed_at(KeyCode::Char('d'), later);
        opened.pressed_at(KeyCode::Char('1'), later);
        opened.returns(later + Duration::from_secs(2));
        assert_eq!(row_of(&opened, "Gate on a Room"), "", "listed still");
        assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
    }

    /// Holds the line to a note of these parts.
    fn notes(opened: &Opened, parts: &[&str]) {
        let note = opened.window.modes.note.as_deref().unwrap_or_default();
        assert_eq!(note, parts, "the line says something else");
    }

    #[test]
    fn ctrl_g_says_which_cell_is_shown_and_how_far_down_its_lines_his_cursor_is() {
        let mut opened = opened("printf 'at the gate'; sleep 30");
        opened.until("at the gate");
        let at = Instant::now();
        // A window of nine rows gives the cell seven, and its one
        // line is the first of them.
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::CONTROL, at);
        notes(&opened, &["\"Gate on a Room\" [GATE01] 7 lines --14%--"]);
        opened.struck_at(KeyCode::Char('j'), KeyModifiers::NONE, at);
        notes(&opened, &[]);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::CONTROL, at);
        notes(&opened, &["\"Gate on a Room\" [GATE01] 7 lines --28%--"]);
        // With another key held beside Control it is another chord,
        // which names nothing.
        opened.struck_at(
            KeyCode::Char('g'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
            at,
        );
        let said = opened
            .window
            .modes
            .note
            .clone()
            .unwrap_or_default()
            .concat();
        assert!(!said.contains("GATE01"), "it named the cell: {said}");
    }

    #[test]
    fn g_a_says_the_letter_under_his_cursor_and_its_number_as_his_editor_says_them() {
        let mut opened = opened("printf 'at the gate'; sleep 30");
        opened.until("at the gate");
        opened.type_in("0ga");
        notes(&opened, &["<a>  97,  Hex 61,  Octal 141"]);
        // The blank between two words has keys his editor types it
        // by, and his editor says them after its number.
        opened.type_in("llga");
        notes(&opened, &["< >  32,  Hex 20,  Oct 040, Digr SP"]);
        // A row nothing was written on is an empty line.
        opened.type_in("jga");
        notes(&opened, &["NUL"]);
        // It goes at his next key, as any note does.
        opened.type_in("k");
        notes(&opened, &[]);
    }

    #[test]
    fn d_d_over_the_list_of_buffers_takes_its_row_off_the_list_and_closes_no_cell() {
        let mut opened = among_turns();
        // The gate, the rooms, the mirror and the lanes: one to four.
        buffered(&mut opened, &["ROOMS1", "MIRROR", "NEARBY"]);
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "4 of 4"), "{:?}", opened.rows());
        // The choice is on the gate, the one shown; a row down are
        // the rooms, which go with nothing asked.
        opened.type_in("jdd");
        assert!(lists(&opened, "Buffers", "3 of 3"), "{:?}", opened.rows());
        assert_eq!(row_of(&opened, "Rooms Link to Rooms"), "", "listed still");
        notes(&opened, &["buffer 2 deleted", "its cell runs on"]);
        assert!(!opened.window.modes.asks_an_end(), "the line asks");
        assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
        // A count is that many rows from the chosen one, now the
        // mirror's, and past the list's end what rows there are: it
        // and the lanes.
        opened.type_in("5dd");
        assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
        notes(&opened, &["2 buffers deleted", "their cells run on"]);
        let gate = row_of(&opened, "Gate on a Room");
        assert!(gate.contains("1 %a"), "{gate:?} isn't the one left");
        // No cell was closed by any of it, and none asked to be:
        // the node heard of the rows looked at and the cells opened.
        assert!(opened.closed.try_iter().next().is_none(), "a cell closed");
        let closes = |ask: &String| ask.starts_with("close");
        assert!(!opened.asked().iter().any(closes), "the node was asked");
    }

    #[test]
    fn d_over_rows_selected_in_the_list_of_buffers_unlists_each_the_one_shown_last() {
        let mut opened = among_turns();
        // The gate, shown, was come to from the mirror, the third.
        buffered(&mut opened, &["ROOMS1", "MIRROR"]);
        runs(&mut opened, "ls");
        let _looked = opened.asked();
        // The gate and the rooms are selected and go: the window
        // turns to the mirror, shown before the gate, still a buffer,
        // and as whatever opens a cell does, takes the list away.
        opened.type_in("Vjd");
        let asked = opened.asked();
        assert!(asked.contains(&"join MIRROR".to_owned()), "{asked:?}");
        notes(&opened, &["2 buffers deleted", "their cells run on"]);
        assert!(!opened.window.modes.selects_rows(), "rows are selected");
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        shows_in_normal(&opened, "MIRROR");
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
        let mirror = row_of(&opened, "3 %a");
        assert!(mirror.contains("The Mirror Builds"), "{mirror:?} isn't it");
        assert!(opened.closed.try_iter().next().is_none(), "a cell closed");
    }

    #[test]
    fn bd_with_no_name_is_the_chosen_row_s_over_the_list_of_buffers_and_else_the_one_shown() {
        let mut opened = among_turns();
        buffered(&mut opened, &["ROOMS1", "MIRROR"]);
        runs(&mut opened, "ls");
        // Two rows down from the gate, shown, is the mirror.
        opened.type_in("jj");
        runs(&mut opened, "bd");
        notes(&opened, &["buffer 3 deleted", "its cell runs on"]);
        assert!(lists(&opened, "Buffers", "2 of 2"), "{:?}", opened.rows());
        shows_the_cell(&opened, "GATE01");
        // Over the list of every cell a row is no buffer: with the
        // choice a row up from the gate's, `:bd` is still the gate's,
        // and the rooms take its place, the mirror a buffer no more.
        runs(&mut opened, "Ex");
        opened.type_in("k");
        let _looked = opened.asked();
        runs(&mut opened, "bd");
        let asked = opened.asked();
        assert!(asked.contains(&"join ROOMS1".to_owned()), "{asked:?}");
    }

    #[test]
    fn the_realm_s_next_window_opens_with_the_buffers_the_last_kept_held_by_the_node_or_not() {
        let script = "echo ready; sleep 30";
        let (opens, state) = keeping("buffers", script, Came::Named);
        let kept = state.last("home").beside("buffers").expect("a file");
        let read = || listed_in(&kept);
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        assert_eq!(read(), "GATE01\n", "the cell opened on isn't kept");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "e MIRROR");
        asked_for_and_shown(&mut opened, "MIRROR");
        assert_eq!(read(), "GATE01\nMIRROR\n", "a cell opened isn't kept");
        drop(opened);
        // The next window, on the gate, has both, the gate shown.
        let next = |state: &State| Opens {
            last: state.last("home"),
            ..opens_on(script, Came::Named)
        };
        let mut opened = window_on(next(&state), (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "2 of 2"), "{:?}", opened.rows());
        let gate = row_of(&opened, "Gate on a Room");
        assert!(gate.contains("1 %a"), "{gate:?} isn't the one shown");
        let mirror = row_of(&opened, "The Mirror Builds");
        assert!(mirror.contains("2 #h"), "{mirror:?} isn't a buffer kept");
        // One taken off is kept off.
        runs(&mut opened, "bd 1");
        assert_eq!(read(), "MIRROR\n", "a buffer taken off is kept");
        drop(opened);
        // A cell the node doesn't hold, as none of his is just after
        // a reboot, is a buffer of the next window's still, as a
        // buffer of his editor's leaves its list by `:bd` alone: the
        // window numbers those kept from one, lists the cell it
        // opens on after them, and says the one not held gone, with
        // no mark of a buffer loaded.
        std::fs::write(&kept, "CLOSED\nMIRROR\n").expect("it's written");
        let mut opened = window_on(next(&state), (60, 15));
        opened.until("ready");
        assert_eq!(read(), "CLOSED\nMIRROR\nGATE01\n", "one not held is let go");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "3 of 3"), "{:?}", opened.rows());
        let gate = row_of(&opened, "Gate on a Room");
        assert!(gate.contains("3 %a"), "{gate:?} isn't after those kept");
        let mirror = row_of(&opened, "The Mirror Builds");
        assert!(mirror.contains("2 #h"), "{mirror:?} isn't numbered anew");
        let closed = row_of(&opened, "CLOSED");
        assert!(closed.contains("1    gone"), "{closed:?} isn't said gone");
        // It is found again once the node holds it, as a cell begun
        // again after a boot is: under its name, a buffer hidden.
        node_says(&mut opened, &[says("CLOSED", "shut Doors Open", "quiet")]);
        opened.type_in("j");
        let closed = row_of(&opened, "CLOSED");
        assert!(closed.contains("1  h"), "{closed:?} isn't found again");
        assert!(!closed.contains("gone"), "{closed:?} is said gone still");
        runs(&mut opened, "b closed");
        let asked = opened.asked();
        assert!(asked.contains(&"join CLOSED".to_owned()), "{asked:?}");
    }

    #[test]
    fn the_buffers_a_window_takes_up_say_at_his_first_look_which_come_back_and_which_ended() {
        let script = "echo ready; sleep 30";
        let (opens, state) = keeping("buffers-after-a-boot", script, Came::Named);
        let kept = state.last("home").beside("buffers").expect("a file");
        let mut opened = window_on(opens, (80, 15));
        opened.until("ready");
        opened.window.clock = || NOW;
        assert_eq!(opened.states(), 0, "asked with every buffer's cell held");
        // What the window before kept, read just after a boot: the
        // node holds the gate's cell alone. A test's window is handed
        // what it asks the node by only once it is open, so the
        // buffers are taken up again here, as its opening takes them.
        let was = |address: &str, name: &str, session: &str| {
            format!(
                "{address}\tname={name}\tquest=\tsession={session}\tseen={}\n",
                NOW - 3600
            )
        };
        let before = [
            was("NEARBY", "lanes Are Woven", "s1"),
            was("ROOMS1", "Rooms Link", "s2"),
            was("SPENT1", "spent Rooms Close", "s3"),
        ];
        std::fs::write(&kept, before.concat()).expect("it's written");
        opened.window.takes_up_buffers();
        assert_eq!(
            opened.states(),
            1,
            "the node wasn't asked how their sessions stand as they were taken up"
        );
        // Its answer comes before any key of his can: two it brings
        // back, one not begun yet and one asked for, and one that
        // ended by itself.
        let stand = json!([
            {"key": "session:s1", "kind": "session", "state": "ended", "machine": "kestrel",
                "at": "2026-12-08T11:40:00.000Z",
                "returning": {"state": "waits", "was": "h1", "why": "it waits its turn"}},
            {"key": "session:s2", "kind": "session", "state": "ended", "machine": "kestrel",
                "at": "2026-12-08T11:40:00.000Z", "returning": {"state": "asked", "was": "h2"}},
            {"key": "session:s3", "kind": "session", "state": "ended", "machine": "kestrel",
                "at": "2026-12-08T11:48:00.000Z"},
        ]);
        let heard = Told::Reach(Answered::States(stand.as_array().cloned()));
        opened.window.hear(heard).expect("it hears");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "4 of 4"), "{:?}", opened.rows());
        for (address, says) in [
            ("NEARBY", "waits to start"),
            ("ROOMS1", "starting again"),
            ("SPENT1", "ended 12 min"),
        ] {
            let row = row_of(&opened, address);
            assert!(row.contains(&format!("{says}  {address}")), "{row:?}");
        }
        // And his look asks nothing more, the answer under a minute
        // old: no row waits on one to say what it is.
        assert_eq!(opened.states(), 0, "asked again at his first look");
    }

    #[test]
    fn a_buffer_the_node_holds_no_cell_for_is_listed_gone_opens_nothing_and_goes_by_dd() {
        let script = "echo ready; sleep 30";
        let (opens, state) = keeping("buffers-gone", script, Came::Named);
        let kept = state.last("home").beside("buffers").expect("a file");
        let read = || listed_in(&kept);
        std::fs::create_dir_all(kept.parent().expect("a folder")).expect("it's made");
        let before = "CLOSED\nSTALE1\nSPENT1\nENDED1\nMIRROR\n";
        std::fs::write(&kept, before).expect("it's written");
        let mut opened = window_on(opens, (60, 17));
        opened.until("ready");
        assert_eq!(
            read(),
            format!("{before}GATE01\n"),
            "one not held is let go"
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "ls");
        assert!(lists(&opened, "Buffers", "6 of 6"), "{:?}", opened.rows());
        let _looked = opened.asked();
        // On its row no session is watched, there being none, and
        // Return opens nothing and asks the node nothing.
        opened.type_in("gg");
        assert_eq!(opened.asked(), ["look away"], "a cell not held was watched");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        notes(&opened, &["nothing to open: CLOSED is gone"]);
        assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
        // By its address it is said gone as by its number, though a
        // buffer the node holds is called by a name that holds it.
        node_says(&mut opened, &[says("MIRROR", "the Closed Mirror", "quiet")]);
        runs(&mut opened, "b closed");
        notes(&opened, &["gone: CLOSED"]);
        assert_eq!(opened.asked(), [""; 0], "another was opened for it");
        // `dd` on its row takes it off for good, and says of no cell
        // that it runs on; nor do rows that are each gone.
        opened.type_in("dd");
        notes(&opened, &["buffer 1 deleted"]);
        assert_eq!(read(), "STALE1\nSPENT1\nENDED1\nMIRROR\nGATE01\n");
        opened.type_in("2dd");
        notes(&opened, &["2 buffers deleted"]);
        assert_eq!(read(), "ENDED1\nMIRROR\nGATE01\n", "they are kept off");
        // Of rows one of which the node holds, that one's runs on.
        opened.type_in("2dd");
        notes(&opened, &["2 buffers deleted", "their cells run on"]);
        assert_eq!(read(), "GATE01\n", "they are kept off");
        assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
    }

    #[test]
    fn the_realm_s_next_window_goes_back_to_the_cell_its_last_one_left_him_on() {
        let script = "echo ready; sleep 30";
        let state = State::of("window-alternate");
        let next = |state: &State, on: &str| {
            let mut opens = opens_on(script, Came::Named);
            opens.cell = cells::at(&opens.held, on).expect("it's held");
            opens.last = state.last("home");
            let mut opened = window_on(opens, (60, 15));
            opened.until("ready");
            opened.press(KeyCode::Esc, KeyModifiers::NONE);
            opened
        };
        let caret = |opened: &mut Opened, seconds: u64| {
            let at = Instant::now() + Duration::from_secs(seconds);
            opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
        };
        // A window he opened and went nowhere from is the one he was
        // last in: the next, on another cell, goes back to its cell.
        drop(next(&state, "GATE01"));
        let mut opened = next(&state, "MIRROR");
        caret(&mut opened, 60);
        asked_for_and_shown(&mut opened, "GATE01");
        caret(&mut opened, 62);
        asked_for_and_shown(&mut opened, "MIRROR");
        drop(opened);
        // The next window opens on the gate: the mirror, which the
        // last one showed, is the cell before it.
        let mut opened = next(&state, "GATE01");
        runs(&mut opened, "ls");
        let mirror = row_of(&opened, "The Mirror Builds");
        assert!(mirror.contains("2 #h"), "{mirror:?} isn't the one before");
        let _looked = opened.asked();
        caret(&mut opened, 60);
        left_the_list_for(&mut opened, "MIRROR");
        caret(&mut opened, 62);
        asked_for_and_shown(&mut opened, "GATE01");
        drop(opened);
        // One that opens on the cell the last showed goes back to the
        // one that window showed before it.
        let mut opened = next(&state, "GATE01");
        caret(&mut opened, 60);
        asked_for_and_shown(&mut opened, "MIRROR");
        caret(&mut opened, 62);
        asked_for_and_shown(&mut opened, "GATE01");
        // A cell taken off the list since is none to go back to.
        runs(&mut opened, "bd 2");
        drop(opened);
        let mut opened = next(&state, "GATE01");
        caret(&mut opened, 60);
        said_in_normal(&opened, "E23: No alternate file");
        let asked = opened.asked();
        assert_eq!(asked, [""; 0], "a cell that is no buffer was asked for");
    }

    #[test]
    fn the_leader_s_n_goes_on_to_the_next_cell_that_needs_him_and_b_back_to_the_one_before() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.leads('b');
        said_in_normal(&opened, "E23: No alternate file");
        assert_eq!(opened.asked(), [""; 0], "back asked the node of no cell");
        // The mirror needs him. Refused, it isn't the cell shown, so
        // there is still no cell before this one.
        opened.type_in(" n");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        said_in_normal(&opened, "opening The Mirror Builds");
        // The one key heard while it opens is said beside it, where
        // the line has the room.
        let note = ["opening The Mirror Builds", "Esc leaves it"].map(str::to_owned);
        assert_eq!(opened.window.modes.note.as_deref(), Some(&note[..]));
        opened.hears_refused("MIRROR");
        said_in_normal(&opened, "MIRROR has nothing to join");
        opened.type_in(" b");
        said_in_normal(&opened, "E23: No alternate file");
        // Asked for again, the letter is let go and tapped once more,
        // long after, while the node is waited on: that asks nothing
        // new and leaves it opening.
        let asked = Instant::now();
        opened.type_in(" n");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        // Typed ahead of the node's answer, the keys that would give
        // the cell left its keys and a line reach neither cell.
        opened.type_in("iz");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let let_go = KeyEvent::new_with_kind(
            KeyCode::Char('n'),
            KeyModifiers::NONE,
            crossterm::event::KeyEventKind::Release,
        );
        let soon = asked + Duration::from_millis(80);
        let heard = Told::Terminal(Event::Key(let_go), soon);
        opened.window.hear(heard).expect("it hears");
        let again = asked + Duration::from_secs(2);
        opened.pressed_at(KeyCode::Char('n'), again);
        assert_eq!(opened.asked(), [""; 0], "n again asked anew");
        said_in_normal(&opened, "opening The Mirror Builds");
        opened.hears_joined("MIRROR", TWICE);
        opened.until("the mirror");
        // The keys stay the window's, and the letter still held says
        // nothing over the cell opened.
        for wait in [200, 225] {
            opened.pressed_at(KeyCode::Char('n'), again + Duration::from_millis(wait));
        }
        shows_in_normal(&opened, "MIRROR");
        // So nothing reached the cell until i gave it the keys, once
        // what was typed ahead had paused.
        opened.pressed_at(KeyCode::Char('i'), again + Duration::from_secs(2));
        opened.type_in("x");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.type_in("y");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got [x][y]");
        // No other cell needs him now.
        opened.leads('n');
        said_in_normal(&opened, "no other cell needs you");
        assert_eq!(opened.asked(), [""; 0], "next asked the node of no cell");
        // Back is the cell shown before, and back again is this one:
        // the same key goes between the two.
        opened.type_in(" b");
        assert_eq!(opened.asked(), ["join GATE01"]);
        let joined = joins(&opened, "GATE01", "echo the gate; sleep 30");
        opened.window.hear(joined).expect("it hears");
        opened.until("the gate");
        shows_in_normal(&opened, "GATE01");
        opened.type_in(" b");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        // A cell the node has let go is said gone by the name it had,
        // and nothing is asked.
        let joined = joins(&opened, "MIRROR", "echo the mirror again; sleep 30");
        opened.window.hear(joined).expect("it hears");
        opened.until("the mirror again");
        let gone = json!({"gone": ["cell:GATE01"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
        opened.type_in(" b");
        said_in_normal(&opened, "gone: Gate on a Room");
        assert_eq!(
            opened.asked(),
            [""; 0],
            "back asked the node of a cell gone"
        );
    }

    /// A cell as the node says one that needs him or doesn't.
    fn says(address: &str, name: &str, standing: &str) -> Value {
        json!({"key": format!("cell:{address}"), "kind": "cell", "type": "session",
            "name": address, "title": format!("\u{3c0} - {name} - world"), "id": address,
            "standing": standing})
    }

    /// The gate as the node says it once its program says its line,
    /// which that program draws itself or leaves to the portal.
    fn gate_says_its_line(drawn: bool) -> Value {
        json!({"changed": [
            {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
                "title": "π - Gate on a Room - core.nix", "id": "s1", "standing": "moving",
                "footer": {"drawn": drawn,
                    "left": [{"text": "~/src/core", "rank": 1}],
                    "right": [{"text": "main", "rank": 0}]}},
        ]})
    }

    /// The portal's line, the row over the window's last.
    fn line_of(opened: &Opened) -> String {
        let mut rows = opened.rows();
        rows.pop();
        rows.pop().unwrap_or_default()
    }

    /// Whether a line says the gate's own line, its left after the
    /// mode and its right before the counts.
    fn says_the_gate_s_line(line: &str) -> bool {
        line.contains("  ~/src/core  ") && line.ends_with("  main  W 1")
    }

    #[test]
    fn the_line_says_the_cell_s_own_line_while_its_program_draws_none() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 9));
        opened.until("ready");
        let line = line_of(&opened);
        assert!(!line.contains("core"), "a line nobody said: {line:?}");
        let mut hears = |drawn: bool| {
            let heard = Told::Node(Heard::Answer(gate_says_its_line(drawn)));
            opened.window.hear(heard).expect("it hears");
            line_of(&opened)
        };
        let line = hears(false);
        assert!(says_the_gate_s_line(&line), "{line:?}");
        // A line the program draws itself is said once, by it.
        let line = hears(true);
        assert!(
            !line.contains("core") && !line.contains("main") && line.ends_with("W 1"),
            "a line the program draws is said under it again: {line:?}"
        );
        let line = hears(false);
        assert!(says_the_gate_s_line(&line), "{line:?}");
        // A cell the node no longer holds says nothing of its line.
        let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:GATE01"]})));
        opened.window.hear(gone).expect("it hears");
        let line = line_of(&opened);
        assert!(
            !line.contains("core"),
            "a cell gone says its line: {line:?}"
        );
    }

    #[test]
    fn a_window_opens_saying_the_line_its_cell_s_program_draws_none_of() {
        let mut opens = opens_on("echo ready; sleep 30", Came::Named);
        opens.held.took(&gate_says_its_line(false));
        let mut opened = window_on(opens, (60, 9));
        opened.until("ready");
        let line = line_of(&opened);
        assert!(says_the_gate_s_line(&line), "{line:?}");
    }

    #[test]
    fn a_record_s_line_says_nothing_of_the_line_of_the_cell_under_it() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        let heard = Told::Node(Heard::Answer(gate_says_its_line(false)));
        opened.window.hear(heard).expect("it hears");
        let line = line_of(&opened);
        assert!(says_the_gate_s_line(&line), "{line:?}");
        records(&mut opened);
        let line = line_of(&opened);
        assert!(
            !line.contains("core") && !line.contains("main"),
            "a record's line says the line of the cell under it: {line:?}"
        );
        opened.type_in(":q");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        back_at_the_gate(&mut opened, ":q");
        let line = line_of(&opened);
        assert!(says_the_gate_s_line(&line), "{line:?}");
    }

    #[test]
    fn next_goes_round_the_cells_that_need_him_by_name_from_the_place_of_the_cell_shown() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        // The node says changes, each mended into what's held. Three
        // need him now, this one among them. By name they go
        // Gate on a Room, Lanes Are Woven, The Mirror Builds, and round;
        // by address, or as the node holds them, the mirror comes
        // before the lanes.
        let hears = |opened: &mut Opened, cells: Value| {
            let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
            opened.window.hear(heard).expect("it hears");
        };
        let more = json!([
            says("GATE01", "Gate on a Room", "needs-you"),
            says("MOVING", "Busy Elsewhere", "moving"),
            says("NEARBY", "lanes Are Woven", "needs-you"),
        ]);
        hears(&mut opened, more);
        let asked_and_shown = |opened: &mut Opened, next: &str| {
            assert_eq!(opened.asked(), [format!("join {next}")]);
            // Each cell asks to hear of its terminal's focus.
            let script = format!("printf '\\033[?1004h'; echo at {next}; sleep 30");
            opened.hears_joined(next, &script);
            opened.until(&format!("at {next}"));
        };
        let goes = |opened: &mut Opened, next: &str| {
            opened.leads('n');
            asked_and_shown(opened, next);
        };
        goes(&mut opened, "NEARBY");
        // Answered, the lanes need him no more; next still goes on from
        // their place, to the mirror and not round to the gate.
        hears(
            &mut opened,
            json!([says("NEARBY", "lanes Are Woven", "quiet")]),
        );
        goes(&mut opened, "MIRROR");
        goes(&mut opened, "GATE01");
        // A cell that can't be opened is gone on from, not stuck at.
        hears(
            &mut opened,
            json!([says("NEARBY", "lanes Are Woven", "needs-you")]),
        );
        // Pressed again before the node has answered, next asks
        // nothing new and goes on from nothing: the lanes still open.
        opened.leads('n');
        assert_eq!(opened.asked(), ["join NEARBY"]);
        opened.type_in(" n");
        assert_eq!(opened.asked(), [""; 0], "next again asked anew");
        said_in_normal(&opened, "opening lanes Are Woven");
        opened.hears_refused("NEARBY");
        // Once he does anything else, a scroll here, next is counted
        // from the cell shown again, and asks for the lanes once more.
        // The scroll comes two seconds on, what was typed ahead done.
        let later = Instant::now() + Duration::from_secs(2);
        opened.struck_at(KeyCode::Char('e'), KeyModifiers::CONTROL, later);
        opened.type_in(" n");
        assert_eq!(opened.asked(), ["join NEARBY"]);
        // This time its join can't start, which is gone on from too.
        let lanes = cells::at(&opened.window.held, "NEARBY").expect("it's held");
        let words = vec!["no-such-program-for-a-portal".to_owned()];
        let unjoined = Told::Reach(Answered::Words(Box::new(lanes), Ok(words)));
        opened.window.hear(unjoined).expect("it hears");
        // Pressed again with nothing of his between, whatever the
        // terminal says of its focus, which the cell shown hears of,
        // it goes on to the mirror. The keys are the window's since
        // the scroll, so the leader and its n are all he presses.
        let focus = Told::Terminal(Event::FocusGained, Instant::now());
        opened.window.hear(focus).expect("it hears");
        opened.type_in(" n");
        asked_and_shown(&mut opened, "MIRROR");
        // A cell shown is the place again: one that comes to need him
        // between the lanes and the mirror isn't gone back to.
        hears(
            &mut opened,
            json!([says("LISTS1", "Lists Are Edited", "needs-you")]),
        );
        goes(&mut opened, "GATE01");
        // Only next goes on from a cell refused: back to the mirror,
        // refused, leaves next counting from the cell shown, to the
        // lanes and not to the zones after the mirror.
        hears(
            &mut opened,
            json!([says("ZONES1", "Zones Open", "needs-you")]),
        );
        opened.type_in(" b");
        assert_eq!(opened.asked(), ["join MIRROR"]);
        opened.hears_refused("MIRROR");
        opened.type_in(" n");
        assert_eq!(opened.asked(), ["join NEARBY"]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // A node gone silent may hold cells that need him unheard, so
        // with none to go to next says that, as the line's counts do.
        let quiet = ["NEARBY", "MIRROR", "LISTS1", "ZONES1"].map(|cell| says(cell, cell, "quiet"));
        hears(&mut opened, json!(quiet));
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        opened.type_in(" n");
        said_in_normal(&opened, "no word on who needs you");
        assert_eq!(opened.asked(), [""; 0], "next asked a silent node");
    }

    #[test]
    fn return_read_as_a_cell_is_refused_wipes_nothing_said_of_it() {
        // The node says nothing joins it; or it gives words no program
        // answers to.
        for refused in [true, false] {
            let (mut opened, now) = chose_the_mirror_long_ago();
            let answer = if refused {
                refuses(&opened, "MIRROR")
            } else {
                let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
                let words = vec!["no-such-program-for-a-portal".to_owned()];
                Told::Reach(Answered::Words(Box::new(mirror), Ok(words)))
            };
            opened.window.hear(answer).expect("it hears");
            let said = under(&opened);
            assert!(
                names_normal(&opened.rows()[13])
                    && said.to_lowercase().contains("mirror")
                    && !said.contains("opening"),
                "{said:?}"
            );
            for wait in [100, 400] {
                opened.returns(now + Duration::from_millis(wait));
            }
            assert_eq!(under(&opened), said, "Return wiped what was said unread");
        }
    }

    #[test]
    fn a_cell_the_node_let_go_while_it_opened_stands_as_nothing_it_last_said() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.type_in("mirror");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let joined = joins(&opened, "MIRROR", "echo the mirror; sleep 30");
        let gone = json!({"gone": ["cell:MIRROR"]});
        opened
            .window
            .hear(Told::Node(Heard::Answer(gone)))
            .expect("it hears");
        opened.window.hear(joined).expect("it hears");
        opened.until("the mirror");
        assert_eq!(opened.window.cell.address, "MIRROR");
        assert_eq!(opened.window.cell.standing, Standing::Unsaid);
    }

    #[test]
    fn an_answer_that_comes_after_another_key_opens_nothing_under_what_s_typed() {
        let mut opened = opened_in(
            "echo ready; read -r word; echo got $word; sleep 30",
            (60, 15),
        );
        opened.until("ready");
        opened.finds();
        opened.type_in("mirror");
        let chose = Instant::now();
        opened.returns(chose);
        // Return held is still the Return that chose the cell, and so
        // is Return pressed again while a slow node is waited on, with
        // its own repeat: none goes back to the cell left.
        let again = chose + Duration::from_secs(5);
        for at in [chose + Duration::from_millis(200), again] {
            opened.returns(at);
        }
        opened.returns(again + Duration::from_millis(200));
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        assert!(
            under(&opened).contains("opening The Mirror Builds"),
            "Return held gave the cell left its keys: {:?}",
            opened.rows()
        );
        // What he types ahead of the node's answer reaches neither
        // cell and leaves it opening.
        opened.type_in("ix");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert!(
            under(&opened).contains("opening The Mirror Builds"),
            "a key typed ahead left it unopened: {:?}",
            opened.rows()
        );
        // Escape leaves it unopened. He goes back to the cell he was
        // in and types; the node's answer comes after.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("ix");
        let joined = joins(&opened, "MIRROR", "echo the mirror; sleep 30");
        opened.window.hear(joined).expect("it hears");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let (rows, _) = opened.until("got x");
        assert_eq!(
            opened.window.cell.address, "GATE01",
            "a late answer swapped the cell under what was typed: {rows:#?}"
        );
        // Nor does a late refusal take the keys from the cell.
        opened.finds();
        opened.type_in("mirror");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('i'), KeyModifiers::NONE);
        let refused = refuses(&opened, "MIRROR");
        opened.window.hear(refused).expect("it hears");
        let line = &opened.rows()[13];
        assert!(
            opened.window.modes.mode == Mode::Cell && !line.contains("nothing to join"),
            "a late refusal took the keys: {line:?}"
        );
    }

    #[test]
    fn return_opens_the_cell_the_choice_was_moved_to_and_nothing_where_none_answers() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.asked();
        // What needs Joel is first, so the window's own cell is second.
        opened.press(KeyCode::Char('j'), KeyModifiers::CONTROL);
        assert_eq!(opened.asked(), ["look GATE01"]);
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(opened.asked(), ["look MIRROR"]);
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        // The cell is asked for, and its session watched no more.
        assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
        opened.finds();
        opened.type_in("no such cell");
        opened.asked();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            opened.asked(),
            [""; 0],
            "Return asked for a cell none answers"
        );
        assert!(
            opened
                .rows()
                .iter()
                .any(|row| row.trim() == "no cell answers that"),
            "Return on nothing took the finder away"
        );
    }

    #[test]
    fn a_finder_floated_again_asks_anew_and_one_the_node_couldn_t_answer_is_asked_again() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.finds();
        assert_eq!(opened.asked(), ["look MIRROR"]);
        let seen = json!({"presence": {"strip": {"now": {"text": "Polishing the glass"}}}});
        // The mirror's session is s2, which is what an answer goes by.
        let answered = Answered::Seen("s2".to_owned(), Some(seen));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        opened.closes_the_finder();
        opened.type_in(" f");
        // The finder gone, no session is watched; floated again, the
        // mirror's is watched anew.
        let again = ["look away", "look MIRROR"];
        assert_eq!(opened.asked(), again, "an old answer was kept");
        let says =
            |opened: &Opened, words: &str| opened.rows().iter().any(|row| row.contains(words));
        assert!(
            !says(&opened, "Polishing"),
            "what the last finder was told is shown as now's"
        );
        assert!(
            says(&opened, "its lines aren't read yet"),
            "lines the node hasn't said are left blank, as if it said none"
        );
        // The node gives nothing; the next look at the choice asks again.
        let nothing = Answered::Seen("s2".to_owned(), None);
        opened.window.hear(Told::Reach(nothing)).expect("it hears");
        let elsewhere = json!({"changed": [{"key": "cell:GATE01", "standing": "quiet"}]});
        let heard = Told::Node(Heard::Answer(elsewhere));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(
            opened.asked(),
            [""; 0],
            "what the node says of another cell asked again"
        );
        opened.type_in("m");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        // Its session is watched, so what the node says of it is shown
        // each time, and its cell's record moving asks nothing.
        for now in ["Polishing the glass", "The glass is clear"] {
            let seen = json!({"presence": {"strip": {"now": {"text": now}}}});
            let answered = Answered::Seen("s2".to_owned(), Some(seen));
            opened.window.hear(Told::Reach(answered)).expect("it hears");
            assert!(says(&opened, now), "the preview doesn't say {now:?}");
        }
        assert!(
            !says(&opened, "Polishing") && !says(&opened, "aren't read"),
            "what the session said before is still shown"
        );
        let moved = json!({"changed": [{"key": "cell:MIRROR", "standing": "stuck"}]});
        let heard = Told::Node(Heard::Answer(moved));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(opened.asked(), [""; 0], "a cell that moved was asked again");
        assert!(says(&opened, "The glass is clear"), "its lines went");
        // Only a cell that comes to be another session is looked at
        // again, and the first one's lines aren't shown as its own.
        let another = json!({"changed": [{"key": "cell:MIRROR", "id": "id-ANOTHER"}]});
        let heard = Told::Node(Heard::Answer(another));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        assert!(
            !says(&opened, "The glass is clear") && says(&opened, "aren't read"),
            "another session's lines are shown as this one's"
        );
        // What the first session's watch says late, before it is
        // shut, isn't taken for the session the cell is now.
        let late = json!({"presence": {"strip": {"now": {"text": "Said too late"}}}});
        let answered = Answered::Seen("s2".to_owned(), Some(late));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        assert!(
            !says(&opened, "Said too late") && says(&opened, "aren't read"),
            "a late answer of the session it was is shown as the cell's"
        );
        let seen = json!({"presence": {"strip": {"now": {"text": "Another's own"}}}});
        let answered = Answered::Seen("id-ANOTHER".to_owned(), Some(seen));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        assert!(says(&opened, "Another's own"), "its own lines aren't shown");
    }

    #[test]
    fn a_chosen_cell_the_node_lets_go_leaves_no_session_watched() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.finds();
        opened.type_in("mirror");
        assert_eq!(opened.asked(), ["look MIRROR"]);
        // The one cell the list holds goes: the choice rests on none,
        // and the session it looked at is watched no more.
        let gone = json!({"gone": ["cell:MIRROR"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(
            opened.asked(),
            ["look away"],
            "a cell that went left its session watched"
        );
        // Nothing is watched, so the finder going has nothing to end.
        opened.closes_the_finder();
        assert_eq!(opened.asked(), [""; 0], "a watch was ended twice");
    }

    #[test]
    fn a_finder_whose_window_shrinks_under_it_stands_down_and_words_no_shell_runs_are_said() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        let shrunk = Told::Terminal(Event::Resize(60, 7), Instant::now());
        opened.window.hear(shrunk).expect("it hears");
        // The finder stood down, the session it looked at is watched
        // no more, as when a key puts it away.
        let stood_down = ["look MIRROR", "look away"];
        assert_eq!(opened.asked(), stood_down, "a finder with no room");
        let rows = opened.rows();
        assert!(
            names_normal(&rows[5]) && rows[6].contains("no room"),
            "{rows:#?}"
        );
        let grown = Told::Terminal(Event::Resize(60, 15), Instant::now());
        opened.window.hear(grown).expect("it hears");
        opened.type_in(" f");
        opened.type_in("mirror");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
        let words = vec!["no-such-program-for-a-portal".to_owned()];
        let answered = Answered::Words(Box::new(mirror), Ok(words));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        let rows = opened.rows();
        assert_eq!(rows[0], "ready", "the window left its cell for nothing");
        assert!(
            names_normal(&rows[13]) && rows[14].contains("couldn't join"),
            "{:?}",
            &rows[13..]
        );
        // The join it still holds is the one it hears.
        let ended = opened
            .window
            .hear(Told::Cell(0, Said::Exit))
            .expect("it hears");
        assert!(ended.is_some(), "the join the window kept is heard no more");
    }

    #[test]
    fn the_list_follows_the_node_under_a_finder_with_the_choice_kept_on_its_cell() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        opened.finds();
        opened.press(KeyCode::Down, KeyModifiers::NONE);
        let chosen = |opened: &Opened| {
            let frame = opened.window.frame();
            let turned = |row: u16| frame.get(12, row).style.looks.has(Looks::INVERSE);
            (5..7)
                .filter(|row| turned(*row))
                .map(|row| frame.row_text(row).trim().to_owned())
                .collect::<Vec<String>>()
        };
        let on_gate = chosen(&opened);
        assert!(
            on_gate.len() == 1 && on_gate[0].starts_with("Gate on a Room"),
            "{on_gate:?}"
        );
        // The mirror stops needing him, so the gate, moving, is first.
        let moved = json!({"changed": [{"key": "cell:MIRROR", "standing": "quiet"}]});
        let heard = Told::Node(Heard::Answer(moved));
        opened.window.hear(heard).expect("it hears");
        let rows = opened.rows();
        assert!(
            rows[5].trim().starts_with("Gate on a Room")
                && rows[6].trim().starts_with("The Mirror Builds"),
            "the list didn't follow the node: {rows:#?}"
        );
        let still = chosen(&opened);
        assert!(
            still.len() == 1 && still[0].starts_with("Gate on a Room"),
            "the choice left its cell as the list moved: {still:?}"
        );
        // A cell the node drops leaves the list.
        let gone = json!({"gone": ["cell:MIRROR"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
        assert!(
            !opened.rows().iter().any(|row| row.contains("MIRROR")),
            "a cell the node dropped is still listed"
        );
    }

    #[test]
    fn tab_after_e_offers_the_cells_as_the_finder_s_list_has_them() {
        let mut opened = among_turns();
        // With nothing said: the mirror, which needs him, then the
        // lanes, the rooms and the gate by the turns they took, the
        // newest first, which isn't how their names would place them.
        opened.type_in(":e ");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 4");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 4");
        // A turn taken while he goes through them moves none: the
        // gate, now the list's second, is still the fourth offered.
        let later = [turned("GATE01", "Gate on a Room", "moving", 40)];
        node_says(&mut opened, &later);
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e ROOMS1", "Rooms Link to Rooms \u{b7} 3 of 4");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e GATE01", "Gate on a Room \u{b7} 4 of 4");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // With a word said, the cell whose address starts with it,
        // then those whose names hold it as the list has them: the
        // mirror, which needs him, before the gate, which its name
        // would put first.
        opened.type_in(":e ro");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e ROOMS1", "Rooms Link to Rooms \u{b7} 1 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 2 of 3");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        written_and_said(&opened, "e GATE01", "Gate on a Room \u{b7} 3 of 3");
    }

    /// A cell as the node says one that last took a turn at a minute
    /// of the fourth hour of a day.
    fn turned(address: &str, name: &str, standing: &str, minute: u8) -> Value {
        let mut said = says(address, name, standing);
        said["usage"] = json!({"last_turn": format!("2026-12-07T04:{minute:02}:00.000Z")});
        said
    }

    #[test]
    fn a_list_keeps_the_order_it_floated_in_as_cells_take_turns_until_he_types() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let hears = |opened: &mut Opened, cells: Value| {
            let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
            opened.window.hear(heard).expect("it hears");
        };
        let both = json!([
            turned("GATE01", "Gate on a Room", "moving", 10),
            turned("ROOMS1", "Rooms Link to Rooms", "moving", 20),
        ]);
        hears(&mut opened, both);
        opened.finds();
        let listed = |opened: &Opened| -> Vec<String> {
            let rows = opened.rows();
            // A cell that needs him has the theme's mark before it.
            let unmarked = |row: &String| row.trim().trim_start_matches("W ").to_owned();
            let named = |row: &String| unmarked(row).chars().take(5).collect();
            rows[5..8].iter().map(named).collect()
        };
        // The mirror needs him; of the two moving, the rooms' turn was
        // the later, which isn't how their names would place them.
        let floated = ["The M", "Rooms", "Gate "];
        assert_eq!(listed(&opened), floated);
        let later = json!([turned("GATE01", "Gate on a Room", "moving", 30)]);
        hears(&mut opened, later);
        assert_eq!(listed(&opened), floated, "a turn moved the list under him");
        opened.press(KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(
            listed(&opened),
            floated,
            "moving along the list laid it anew"
        );
        // Nor do the list's own keys lay it anew: the row he counted
        // to is the cell Return then opens.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        for keys in ["n", "N", "2G", "1gg"] {
            opened.type_in(keys);
            assert_eq!(listed(&opened), floated, "{keys} laid the list anew");
        }
        for pages in ['d', 'f', 'b', 'u'] {
            opened.press(KeyCode::Char(pages), KeyModifiers::CONTROL);
            assert_eq!(listed(&opened), floated, "Ctrl+{pages} laid it anew");
        }
        // Typed into, it is laid by the turns taken since.
        opened.type_in("i");
        opened.press(KeyCode::Char('o'), KeyModifiers::NONE);
        assert_eq!(listed(&opened), ["The M", "Gate ", "Rooms"]);
        // And a list floated again is laid as the cells now stand.
        opened.closes_the_finder();
        let again = json!([turned("ROOMS1", "Rooms Link to Rooms", "moving", 40)]);
        hears(&mut opened, again);
        opened.finds();
        assert_eq!(listed(&opened), floated);
    }

    #[test]
    fn a_row_says_how_long_ago_its_cell_took_a_turn_as_of_now_where_it_floated() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 15));
        opened.until("ready");
        let hears = |opened: &mut Opened, cells: Value| {
            let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
            opened.window.hear(heard).expect("it hears");
        };
        // A cell as the node says one that took a turn at a time of
        // the day the window under test reads its clock on.
        let turned_at = |address: &str, name: &str, time: &str| {
            let mut said = says(address, name, "moving");
            said["usage"] = json!({"last_turn": format!("2026-12-08T{time}.000Z")});
            said
        };
        let both = json!([
            turned_at("GATE01", "Gate on a Room", "11:40:00"),
            turned_at("ROOMS1", "Rooms Link to Rooms", "08:30:00"),
        ]);
        hears(&mut opened, both);
        opened.finds();
        let row = |opened: &Opened, name: &str| -> (usize, String) {
            let rows = opened.rows();
            let at = rows.iter().position(|row| row.contains(name));
            let at = at.unwrap_or_else(|| panic!("no row names {name}: {rows:?}"));
            (at, rows[at].trim_end().to_owned())
        };
        let (gate, said) = row(&opened, "Gate on a Room");
        assert!(said.ends_with("  20 min  GATE01"), "{said:?}");
        let (rooms, said) = row(&opened, "Rooms Link");
        assert!(said.ends_with("  3 h  ROOMS1"), "{said:?}");
        assert_eq!(rooms, gate + 1, "the newer turn isn't the row above");
        // The rooms take a turn while the list floats: their row stays
        // where it is, and says the turn they took.
        let later = json!([turned_at("ROOMS1", "Rooms Link to Rooms", "11:58:00")]);
        hears(&mut opened, later);
        let (stayed, said) = row(&opened, "Rooms Link");
        assert!(said.ends_with("  2 min  ROOMS1"), "{said:?}");
        assert_eq!(stayed, rooms, "a turn moved the row under him");
    }

    #[test]
    fn next_goes_round_the_cells_that_need_him_by_name_whatever_turns_they_take() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let hears = |opened: &mut Opened, cells: Value| {
            let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
            opened.window.hear(heard).expect("it hears");
        };
        // By the turns they took the mirror would come before the
        // lanes; by name the lanes are next after the gate, shown.
        let named = [
            ("NEARBY", "Lanes Are Woven"),
            ("MIRROR", "The Mirror Builds"),
            ("UNSAID", "A Cell That Said No Turn"),
            ("NEARBY", "Lanes Are Woven"),
        ];
        let cells = json!([
            turned("GATE01", "Gate on a Room", "moving", 50),
            turned("MIRROR", "The Mirror Builds", "needs-you", 30),
            turned("NEARBY", "Lanes Are Woven", "needs-you", 20),
            says("UNSAID", "A Cell That Said No Turn", "needs-you"),
        ]);
        hears(&mut opened, cells);
        for (minute, (next, name)) in (51..).zip(named) {
            opened.leads('n');
            assert_eq!(opened.asked(), [format!("join {next}")]);
            let script = format!("echo at {next}; sleep 30");
            opened.hears_joined(next, &script);
            opened.until(&format!("at {next}"));
            // He answers the cell shown, which is then the one whose
            // turn was last and needs him still: an order by turns
            // would start over from it and never reach the third.
            hears(
                &mut opened,
                json!([turned(next, name, "needs-you", minute)]),
            );
        }
    }

    #[test]
    fn the_choice_s_session_is_shown_under_the_list_once_the_node_says_it() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        opened.finds();
        let seen = json!({"presence": {"strip": {"now": {"text": "Polishing the glass"}}}});
        let answered = Answered::Seen("s2".to_owned(), Some(seen));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        let rows = opened.rows();
        assert!(
            rows.iter()
                .any(|row| row.trim() == "now       Polishing the glass"),
            "the chosen cell's line isn't shown: {rows:#?}"
        );
        // The choice moves on, and the cell it left is shown no more.
        opened.press(KeyCode::Down, KeyModifiers::NONE);
        let rows = opened.rows();
        assert!(
            !rows.iter().any(|row| row.contains("Polishing the glass")),
            "one cell's line is shown beside another: {rows:#?}"
        );
    }

    #[test]
    fn a_window_too_small_to_float_a_finder_says_so_and_stays_in_normal() {
        let mut opened = opened_in("echo ready; sleep 30", (100, 9));
        opened.until("ready");
        opened.finds();
        let rows = opened.rows();
        let small = "no room to find \u{b7} the window is too small";
        assert!(names_normal(&rows[7]) && rows[8] == small, "{rows:?}");
        // A window too narrow for all of that still says the first.
        let mut narrow = opened_in("echo ready; sleep 30", (33, 25));
        narrow.until("ready");
        narrow.finds();
        let rows = narrow.rows();
        assert!(
            names_normal(&rows[23]) && rows[24] == "no room to find",
            "{rows:?}"
        );
    }

    #[test]
    fn the_cell_has_every_row_but_the_last_which_is_the_portal_s_line() {
        let mut opened = opened("stty size; sleep 30");
        let (rows, _) = opened.until("7 60");
        assert_eq!(rows[0], "7 60", "the cell wasn't given all but two rows");
        // It opens with the keys the window's, and the line opens
        // with Normal in the three capitals of every mode.
        assert_eq!(rows[7], format!("NOR{}W 1", " ".repeat(54)));
        opened.gives();
        assert_eq!(opened.rows()[7], format!("INS{}W 1", " ".repeat(54)));
    }

    #[test]
    fn a_cell_named_anew_is_known_by_that_name_and_the_line_names_no_cell() {
        // The name is the node's record of the cell, taken again at
        // each thing the node says: a session named anew is known so
        // to a window still open on it, whose line never names it.
        let mut opened = opened("echo ready; sleep 30");
        opened.until("ready");
        let renamed = json!({"key": "cell:GATE01", "title": "π - Gate Rebuilt - core.nix"});
        let heard = Told::Node(Heard::Answer(json!({"changed": [renamed]})));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(opened.window.cell.name, "Gate Rebuilt", "the old name");
        assert_eq!(opened.rows()[7], format!("NOR{}W 1", " ".repeat(54)));
    }

    #[test]
    fn what_s_typed_goes_to_the_cell_and_its_cursor_is_the_window_s() {
        let mut opened = opened("read word; echo got-$word; sleep 30");
        opened.gives();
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
        opened.gives();
        let change = json!({"changed": [
            {"key": "cell:GATE01", "standing": "needs-you"},
        ]});
        opened
            .window
            .hear(Told::Node(Heard::Answer(change)))
            .expect("it hears");
        // Neither says since when, so by name the gate is first.
        opened.waits(&[]);
        // The line counts every cell that needs him, the shown one
        // among them, whoever has the keys.
        let (rows, _) = opened.until("  W 2");
        assert_eq!(rows[7], format!("INS{}W 2", " ".repeat(54)));
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(opened.rows()[7], format!("NOR{}W 2", " ".repeat(54)));
        opened
            .window
            .hear(Told::Node(Heard::Silent))
            .expect("it hears");
        opened.until("the node isn't answering");
        // A node that answers again says every cell whole, and the
        // counts are now's once more.
        let whole = json!({"records": [
            {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
                "title": "π - Gate on a Room - core.nix", "id": "s1", "standing": "quiet"},
        ]});
        opened
            .window
            .hear(Told::Node(Heard::Answer(whole)))
            .expect("it hears");
        assert_eq!(opened.window.cell.standing, Standing::Quiet);
        assert_eq!(opened.rows()[7], "NOR", "a count last heard is still said");
    }

    #[test]
    fn a_cell_the_node_no_longer_holds_stands_as_nothing_it_last_said() {
        let mut opened = opened("sleep 30");
        opened.gives();
        for change in [
            json!({"changed": [{"key": "cell:GATE01", "standing": "needs-you"}]}),
            json!({"gone": ["cell:GATE01"]}),
        ] {
            opened
                .window
                .hear(Told::Node(Heard::Answer(change)))
                .expect("it hears");
        }
        assert_eq!(opened.window.cell.standing, Standing::Unsaid);
        assert_eq!(
            opened.window.frame().row_text(7),
            format!("INS{}W 1", " ".repeat(54)),
            "the cell that went is still counted, or the one elsewhere isn't"
        );
    }

    #[test]
    fn a_window_of_one_row_is_all_the_cell_s() {
        let held = held("moving");
        let (tell, _told) = mpsc::channel();
        let opens = Opens {
            cell: cells::at(&held, "GATE01").expect("it's held"),
            words: ["sh".to_owned(), "-c".to_owned(), "sleep 30".to_owned()].to_vec(),
            held,
            theme: Theme::of(&[], &[]),
            reach: nowhere(),
            came: Came::Named,
            shut: Vec::new(),
            tells: true,
            waits: Some(Waits::new()),
            last: Last::default(),
            shows: Shows::default(),
            seen: Seen::default(),
            logs: None,
        };
        let outs = (Vec::new(), Vec::new());
        let mut window = Window::open(outs, opens, (60, 1), (0, 0), tell).expect("a shell joins");
        assert_eq!(window.joined.size().rows, 1, "the cell was given no row");
        let frame = window.frame();
        assert_eq!(frame.rows, 1);
        assert_eq!(frame.row_text(0), "", "the portal's line took the only row");
        // So is one of two: the line and the row under it are drawn
        // together or not at all.
        let taller = Told::Terminal(Event::Resize(60, 2), Instant::now());
        window.hear(taller).expect("it hears");
        assert_eq!(window.joined.size().rows, 1, "the cell was given no row");
        let frame = window.frame();
        let rows = [frame.row_text(0), frame.row_text(1)];
        assert_eq!(rows, ["", ""], "the portal's line took a row of two");
    }

    #[test]
    fn a_window_on_the_first_cell_listed_has_the_finder_over_it_with_that_cell_chosen() {
        let mut opened = came_in("sleep 30", (60, 15), Came::Listed);
        assert_eq!(opened.window.modes.mode, Mode::Find(String::new()));
        let rows = opened.rows();
        // Both cells the node holds are listed, though nothing was typed
        // to list them by.
        assert!(
            rows.iter().any(|row| {
                let row = row.trim();
                row.starts_with("Cells ") && row.ends_with("2 of 2")
            }),
            "no finder lists the cells over the one opened: {rows:?}"
        );
        // The mirror needs him and so is listed first, but the gate is
        // the cell under the float, as it is where the mirror couldn't
        // be joined: Return there puts the list away over the cell he
        // is looking at, the keys the window's still, and asks the
        // node for no other: only that no session be watched, the
        // finder gone.
        opened.returns(Instant::now() + Duration::from_secs(60));
        assert_eq!(
            opened.asked(),
            ["look away"],
            "the finder's choice wasn't on the cell it floats over"
        );
        assert_eq!(opened.window.modes.mode, Mode::Normal);
    }

    #[test]
    fn a_window_too_small_for_the_finder_it_opens_with_says_so_in_normal() {
        let opened = came_in("sleep 30", (100, 9), Came::Listed);
        let rows = opened.rows();
        let small = "no room to find \u{b7} the window is too small";
        assert!(names_normal(&rows[7]) && rows[8] == small, "{rows:?}");
    }

    /// A cell that says the one line it read.
    const ONCE: &str = "echo ready; read -r a; echo got [$a]; sleep 30";

    /// A cell that says nothing until the file this gives is there, as
    /// one on another machine says nothing until its dial is answered,
    /// and from then is the cell that says the one line it read.
    fn dialled(test: &str) -> (std::path::PathBuf, String) {
        let named = format!("portal-dialled-{test}-{}", std::process::id());
        let gate = std::env::temp_dir().join(named);
        let _ = std::fs::remove_file(&gate);
        let script = format!(
            "until [ -e '{}' ]; do sleep 0.05; done; {ONCE}",
            gate.display()
        );
        (gate, script)
    }

    /// Types `words` and Return as a terminal that read them at `at`.
    fn typed_at(opened: &mut Opened, words: &str, at: Instant) {
        for letter in words.chars() {
            opened.pressed_at(KeyCode::Char(letter), at);
        }
        opened.returns(at);
    }

    #[test]
    fn what_s_typed_as_a_window_opens_on_a_cell_he_didn_t_name_reaches_no_cell() {
        // One that needs him, and the one he was in last, which he
        // named no more than that.
        for came in [Came::Needing, Came::Back] {
            // Read as the window opened, or before: the terminal held
            // it from while the window was starting.
            let before = Instant::now();
            let mut opened = came_in(ONCE, (60, 9), came);
            assert_eq!(
                opened.window.modes.mode,
                Mode::Normal,
                "the keys aren't the window's over the cell {came:?} opened on"
            );
            opened.until_drawn();
            // An i among it would give the cell the keys and the
            // rest, were it Normal's as what he types later is.
            typed_at(&mut opened, "ino", before);
            assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
            // What's typed once he could have read the cell is his:
            // i gives the cell the keys, and the rest is the cell's.
            let later = Instant::now() + Duration::from_secs(60);
            typed_at(&mut opened, "iyes", later);
            let (rows, _) = opened.until("got [");
            assert!(
                rows.iter().any(|row| row == "got [yes]"),
                "what was typed before he could read the cell reached it: {rows:?}"
            );
        }
    }

    /// What a window on the gate opens on that keeps where he was
    /// under a state folder of the test's own, and that folder.
    fn keeping(test: &str, script: &str, came: Came) -> (Opens, State) {
        let state = State::of(&format!("window-{test}"));
        let opens = Opens {
            last: state.last("home"),
            ..opens_on(script, came)
        };
        (opens, state)
    }

    /// The cell the realm's next bare portal would read as where he
    /// was.
    fn kept_under(state: &State) -> Option<String> {
        state.last("home").read()
    }

    /// What a window on the gate opens on that says the cell it shows
    /// under a runtime folder of the test's own, in a terminal of
    /// process 4242, and that folder.
    fn showing(test: &str, script: &str, came: Came) -> (Opens, State) {
        let state = State::of(&format!("window-{test}"));
        let folder = state.0.to_str().expect("a folder named in letters");
        let shows = Shows::of(|name| match name {
            "XDG_RUNTIME_DIR" => Some(folder),
            "KITTY_PID" => Some("4242"),
            _ => None,
        });
        let opens = Opens {
            shows,
            ..opens_on(script, came)
        };
        (opens, state)
    }

    /// The cell the file `name` says a portal shows, or none where
    /// there's no such file.
    fn shown_under(state: &State, name: &str) -> Option<String> {
        let said = std::fs::read_to_string(state.0.join("portal/shows").join(name)).ok()?;
        let (cell, pid) = said.trim_end().split_once(' ').expect("two words");
        assert_eq!(pid, std::process::id().to_string(), "the portal's own");
        Some(cell.to_owned())
    }

    /// The line the file of this portal's own holds, which says it
    /// runs, in which terminal and on which cell; none where there's
    /// no such file.
    fn runs_on(state: &State) -> Option<String> {
        let named = std::process::id().to_string();
        std::fs::read_to_string(state.0.join("portal/open").join(named)).ok()
    }

    #[test]
    fn the_cell_shown_is_said_from_the_window_s_opening_and_only_while_he_looks_at_it() {
        let (opens, state) = showing("shows-looked", "echo ready; sleep 30", Came::Named);
        let mut opened = window_on(opens, (60, 9));
        // Before anything is heard: the shell may ask as it opens.
        assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("GATE01"));
        assert_eq!(shown_under(&state, "GATE01").as_deref(), Some("GATE01"));
        assert_eq!(runs_on(&state).as_deref(), Some("4242 GATE01\n"));
        opened.until("ready");
        let lost = Told::Terminal(Event::FocusLost, Instant::now());
        opened.window.hear(lost).expect("it hears");
        assert_eq!(
            shown_under(&state, "kitty-4242"),
            None,
            "said while unlooked at"
        );
        assert_eq!(
            shown_under(&state, "GATE01"),
            None,
            "said while unlooked at"
        );
        // That the portal runs, and on the gate, is said all the same.
        assert_eq!(runs_on(&state).as_deref(), Some("4242 GATE01\n"));
        // What the cell says meanwhile doesn't say he is back.
        opened.window.joined.write(b"echo more\n".to_vec());
        opened
            .window
            .hear(Told::Node(Heard::Silent))
            .expect("it hears");
        assert_eq!(
            shown_under(&state, "kitty-4242"),
            None,
            "said by what it heard"
        );
        let gained = Told::Terminal(Event::FocusGained, Instant::now());
        opened.window.hear(gained).expect("it hears");
        assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("GATE01"));
        assert_eq!(shown_under(&state, "GATE01").as_deref(), Some("GATE01"));
    }

    #[test]
    fn the_journal_says_each_time_what_the_shell_is_told_of_where_he_looks_changes() {
        let (heard, journal, folder) = journal::tests::listening("looks");
        let (opens, _state) = showing("shows-journalled", "echo ready; sleep 30", Came::Named);
        let mut opened = window_on(opens, (60, 9));
        opened.window.journal = journal;
        opened.until("ready");
        let next = || journal::tests::next(&heard);
        // What the window hears with the keys its terminal's all
        // along changes nothing told, and nothing is said.
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
        assert_eq!(next(), None, "said with nothing changed");
        let lost = Told::Terminal(Event::FocusLost, Instant::now());
        opened.window.hear(lost).expect("it hears");
        let left = next().expect("the keys leaving");
        assert!(
            left.starts_with("MESSAGE=says he looks at no cell, the keys gone: GATE01 (")
                && left.ends_with("\nPORTAL_LOOKS=no\nPORTAL_KEYS=no\n"),
            "the keys leaving was said as {left:?}"
        );
        let lost = Told::Terminal(Event::FocusLost, Instant::now());
        opened.window.hear(lost).expect("it hears");
        assert_eq!(next(), None, "the keys gone still was said again");
        let gained = Told::Terminal(Event::FocusGained, Instant::now());
        opened.window.hear(gained).expect("it hears");
        let back = next().expect("the keys coming back");
        assert!(
            back.starts_with("MESSAGE=says he looks at GATE01 (")
                && back.ends_with("\nPORTAL_LOOKS=yes\nPORTAL_KEYS=yes\n"),
            "the keys coming back was said as {back:?}"
        );
        journal::tests::gone(&folder);
    }

    #[test]
    fn the_journal_says_each_time_the_keys_change_hands_and_by_what() {
        let (heard, journal, folder) = journal::tests::listening("handed");
        let mut opened = opened("seq 40; echo ready; sleep 30");
        opened.window.journal = journal;
        opened.until("ready");
        let next = || journal::tests::next(&heard);
        let hands = |entry: Option<String>| {
            let entry = entry.expect("an entry");
            let fields = entry
                .split_once("PORTAL_TYPES_TO=")
                .expect("whose they are");
            fields.1.to_owned()
        };
        // A window opens with the keys its own, and a key that
        // leaves them so says nothing.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(next(), None, "said with the keys whose they were");
        opened.gives();
        assert_eq!(hands(next()), "the cell\nPORTAL_BY=a key\n");
        // What the window hears that he didn't press changes
        // nothing, and the wheel turned back takes the keys to read
        // by, which is said to be the pointer's doing.
        opened
            .window
            .hear(Told::Node(Heard::Silent))
            .expect("it hears");
        assert_eq!(next(), None, "said with nothing changed");
        opened.points(MouseEventKind::ScrollUp, 2);
        assert_eq!(hands(next()), "the window\nPORTAL_BY=the pointer\n");
        opened.points(MouseEventKind::ScrollDown, 2);
        assert_eq!(next(), None, "the wheel turned on said the keys moved");
        journal::tests::gone(&folder);
    }

    #[test]
    fn a_cell_that_asks_is_told_where_the_focus_is_as_it_asks_and_once_as_it_changes() {
        let hears = |opened: &mut Opened, event: Event| {
            let told = Told::Terminal(event, Instant::now());
            opened.window.hear(told).expect("it hears");
        };
        // Asked with the focus the window's all along, which no
        // terminal says again: the cell is told all the same. What
        // it is told its own terminal echoes, a control spelt out.
        let asks = "printf '\\033[?1004h'; sleep 30";
        let mut opened = window_on(opens_on(asks, Came::Named), (60, 9));
        opened.until("^[[I");
        // The terminal saying what it said last is nothing new.
        for event in [
            Event::FocusGained,
            Event::FocusLost,
            Event::FocusLost,
            Event::FocusGained,
        ] {
            hears(&mut opened, event);
        }
        let (rows, _) = opened.until("^[[I^[[O^[[I");
        let twice = |row: &String| row.contains("^[[I^[[I") || row.contains("^[[O^[[O");
        assert!(!rows.iter().any(twice), "told twice over: {rows:?}");
        // One that hasn't asked is told nothing, and is told where
        // the focus is as it asks: gone, here.
        let later = "read -r go; printf '\\033[?1004h'; echo asked; sleep 30";
        let mut opened = window_on(opens_on(later, Came::Named), (60, 9));
        hears(&mut opened, Event::FocusLost);
        opened.window.joined.write(b"go\n".to_vec());
        let (rows, _) = opened.until("^[[O");
        assert!(
            !rows.iter().any(|row| row.contains("^[[I")),
            "told of a focus it never had: {rows:?}"
        );
        // One that stops asking and asks again, as a harness begun
        // again does, is told again though nothing changed. Each
        // word it says is one no other row holds, the cell's name
        // under it among them: read before the cell said it, the
        // line below was ended before the cell was told.
        let again = "printf '\\033[?1004h'; read -r go; printf '\\033[?1004l'; echo unasked; \
                     read -r go; printf '\\033[?1004h'; echo anew; read -r told; \
                     echo heard ${#told}; sleep 30";
        let mut opened = window_on(opens_on(again, Came::Named), (60, 9));
        opened.until("^[[I");
        opened.window.joined.write(b"go\n".to_vec());
        opened.until("unasked");
        hears(&mut opened, Event::FocusGained);
        opened.window.joined.write(b"go\n".to_vec());
        opened.until("anew");
        hears(&mut opened, Event::FocusGained);
        // Three letters say the focus is its terminal's: its line
        // ended, it says how many it was told.
        opened.window.joined.write(b"\n".to_vec());
        let (rows, _) = opened.until("heard");
        let told = rows.iter().any(|row| row.contains("heard 3"));
        assert!(told, "not told as it asked again: {rows:?}");
    }

    #[test]
    fn a_cell_he_didn_t_name_is_said_under_the_terminal_s_name_alone_as_is_the_next_shown() {
        let (opens, state) = showing("shows-moved", "echo ready; sleep 30", Came::Listed);
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("GATE01"));
        assert_eq!(shown_under(&state, "GATE01"), None, "a cell he didn't name");
        // The cell the window comes to be on while the focus is away
        // is the one it runs on, and none he is said to look at.
        let lost = Told::Terminal(Event::FocusLost, Instant::now());
        opened.window.hear(lost).expect("it hears");
        // Typed once he could have read the list.
        typed_at(
            &mut opened,
            "mirror",
            Instant::now() + Duration::from_secs(60),
        );
        opened.hears_joined("MIRROR", "echo the mirror; sleep 30");
        assert_eq!(
            opened.window.cell.address, "MIRROR",
            "the finder opened none"
        );
        assert_eq!(runs_on(&state).as_deref(), Some("4242 MIRROR\n"));
        assert_eq!(shown_under(&state, "kitty-4242"), None, "said unlooked at");
        let gained = Told::Terminal(Event::FocusGained, Instant::now());
        opened.window.hear(gained).expect("it hears");
        assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("MIRROR"));
        assert_eq!(shown_under(&state, "MIRROR"), None, "nor is this one named");
        // Nothing is said once it ends.
        drop(opened);
        assert_eq!(runs_on(&state), None, "a window gone is said to run");
    }

    #[test]
    fn a_window_whose_join_ends_by_itself_says_no_cell_shown() {
        let script = "echo ready; read -r go; exit 3";
        let (opens, state) = showing("shows-ended", script, Came::Named);
        let mut opened = window_on(opens, (60, 9));
        opened.until("ready");
        assert_eq!(shown_under(&state, "GATE01").as_deref(), Some("GATE01"));
        opened.window.joined.write(b"\n".to_vec());
        let (_, ended) = opened.until("what no cell says");
        assert!(ended.is_some(), "the join didn't end");
        assert_eq!(
            shown_under(&state, "kitty-4242"),
            None,
            "an ended one was said"
        );
        assert_eq!(shown_under(&state, "GATE01"), None, "an ended one was said");
    }

    #[test]
    fn a_cell_is_kept_as_where_he_was_once_it_has_the_keys_and_not_while_he_looks_at_it() {
        let (opens, state) = keeping("listed", "echo ready; sleep 30", Came::Listed);
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        assert_eq!(
            kept_under(&state),
            None,
            "a cell the portal guessed at, the finder over it, was kept"
        );
        // Typed once he could have read the list, and each key after
        // it long enough after the one before.
        let chose = Instant::now() + Duration::from_secs(60);
        let [took, gave] = [2, 4].map(|after| chose + Duration::from_secs(after));
        typed_at(&mut opened, "mirror", chose);
        assert_eq!(kept_under(&state), None, "a cell not yet shown was kept");
        opened.hears_joined("MIRROR", "echo the mirror; sleep 30");
        // He chose it, so it's where he is, the keys the window's.
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        assert_eq!(kept_under(&state).as_deref(), Some("MIRROR"));
        // Back shows the gate and keeps the keys with the window: he
        // reads it, and has yet to be in it.
        opened.struck_at(KeyCode::Esc, KeyModifiers::NONE, took);
        opened.pressed_at(KeyCode::Char(' '), took);
        opened.pressed_at(KeyCode::Char('b'), took);
        opened.hears_joined("GATE01", "echo the gate; sleep 30");
        assert_eq!(opened.window.cell.address, "GATE01", "back went nowhere");
        assert_eq!(
            kept_under(&state).as_deref(),
            Some("MIRROR"),
            "a cell he only looked at was kept"
        );
        opened.pressed_at(KeyCode::Char('i'), gave);
        assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
    }

    #[test]
    fn the_cell_of_work_he_started_is_where_he_was_from_when_it_is_shown() {
        let (opens, state) = keeping("sprouted", "echo ready; sleep 30", Came::Named);
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "Sprout mend it");
        hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
        assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
        // The cell of his new work opens with the keys the window's,
        // and he asked for it by starting it: a bare portal after
        // he quits from it opens on it, and floats no finder over a
        // guess.
        node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
        asked_for_and_shown(&mut opened, "NEARBY");
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        assert_eq!(kept_under(&state).as_deref(), Some("NEARBY"));
        // A cell `:b` shows is one he reads, as it was.
        runs(&mut opened, "b 1");
        asked_for_and_shown(&mut opened, "GATE01");
        let kept = kept_under(&state);
        assert_eq!(kept.as_deref(), Some("NEARBY"), "a cell he only looked at");
    }

    #[test]
    fn a_cell_he_named_is_where_he_was_from_the_window_s_opening() {
        let (opens, state) = keeping("named", "echo ready; sleep 30", Came::Named);
        let mut opened = window_on(opens, (60, 9));
        assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
        // Another window of the realm's gives its own cell the keys;
        // this one, given them again, is where he was last.
        state.last("home").keep("MIRROR");
        opened.until("ready");
        assert_eq!(
            kept_under(&state).as_deref(),
            Some("MIRROR"),
            "what the cell said was taken for his going to it"
        );
        opened.gives();
        assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
        // So is this one once he comes back to its window, the keys
        // its cell's all the while he was in the other.
        state.last("home").keep("MIRROR");
        let focus = Told::Terminal(Event::FocusGained, Instant::now());
        opened.window.hear(focus).expect("it hears");
        assert_eq!(
            kept_under(&state).as_deref(),
            Some("GATE01"),
            "the window he came back to wasn't where he was"
        );
    }

    #[test]
    fn a_cell_whose_join_ends_by_itself_is_where_he_was_no_more() {
        let script = "echo ready; read -r go; exit 3";
        let (opens, state) = keeping("ended", script, Came::Named);
        let mut opened = window_on(opens, (60, 9));
        opened.until("ready");
        assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
        opened.window.joined.write(b"\n".to_vec());
        let (_, ended) = opened.until("what no cell says");
        assert!(
            matches!(ended, Some(Ended::Went { code: Some(3), .. })),
            "the join didn't end as it was told to: {ended:?}"
        );
        // The next bare portal would be put in a cell whose join has
        // just failed, with no finder to leave it by.
        assert_eq!(kept_under(&state), None, "a cell that ended was kept");
    }

    #[test]
    fn what_s_typed_at_a_cell_he_didn_t_name_before_it_draws_reaches_no_cell_however_late() {
        // One that needs him, and the one he was in last.
        for (came, test) in [(Came::Needing, "late"), (Came::Back, "late-back")] {
            let (gate, script) = dialled(test);
            let began = Instant::now();
            let mut opened = came_in(&script, (60, 9), came);
            // A minute after the window opened, at a screen still
            // empty: an i among it gives the cell no keys.
            typed_at(&mut opened, "ino", began + Duration::from_secs(60));
            assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
            std::fs::write(&gate, "").expect("the gate opened");
            opened.until_drawn();
            let _ = std::fs::remove_file(&gate);
            // Half a second after it drew with nothing typed, the keys
            // are his, and i gives them to the cell.
            typed_at(&mut opened, "iyes", Instant::now() + Duration::from_secs(1));
            let (rows, _) = opened.until("got [");
            assert!(
                rows.iter().any(|row| row == "got [yes]"),
                "what was typed before the cell {came:?} opened drew anything reached it: {rows:?}"
            );
        }
    }

    #[test]
    fn what_s_typed_as_a_cell_he_didn_t_name_first_draws_reaches_no_cell() {
        let (gate, script) = dialled("drawn");
        let mut opened = came_in(&script, (60, 9), Came::Needing);
        // The window opened a minute ago by the keys' clock, and
        // nothing has been typed at it since.
        let opened_at = Instant::now().checked_sub(Duration::from_secs(60));
        let opened_at = opened_at.expect("a clock a minute old");
        opened.window.modes.opened_unnamed(opened_at);
        std::fs::write(&gate, "").expect("the gate opened");
        opened.until_drawn();
        let _ = std::fs::remove_file(&gate);
        // Read just as the cell drew, which he can't yet have read.
        typed_at(&mut opened, "ino", Instant::now());
        assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
        typed_at(&mut opened, "iyes", Instant::now() + Duration::from_secs(1));
        let (rows, _) = opened.until("got [");
        assert!(
            rows.iter().any(|row| row == "got [yes]"),
            "what was typed as the cell first drew reached it: {rows:?}"
        );
    }

    #[test]
    fn the_keys_are_his_to_take_from_a_cell_that_hasn_t_drawn_and_his_from_then() {
        // By Escape, or by the two keys the line names where the
        // window's terminal can't tell Escape from the one with Shift.
        let escape = [(KeyCode::Esc, KeyModifiers::NONE)];
        let two = [
            (KeyCode::Char('\\'), KeyModifiers::CONTROL),
            (KeyCode::Char('n'), KeyModifiers::CONTROL),
        ];
        for takes in [&escape[..], &two] {
            let mut opened = came_in("sleep 30", (60, 9), Came::Needing);
            let late = Instant::now() + Duration::from_secs(60);
            // Until he does, what closes a window is dropped as all
            // he types is, though the keys are the window's.
            typed_at(&mut opened, ":q", late);
            assert!(opened.window.unread, "what he typed blind was heard");
            for (code, held) in takes {
                opened.struck_at(*code, *held, late);
            }
            assert!(
                !opened.window.unread && opened.window.modes.mode == Mode::Normal,
                "the keys couldn't be taken at a cell with nothing drawn by {takes:?}"
            );
            for letter in ":q".chars() {
                opened.pressed_at(KeyCode::Char(letter), late);
            }
            let key = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            let ended = opened.window.hear(Told::Terminal(key, late));
            assert_eq!(
                ended.expect("it hears"),
                Some(Ended::Left),
                "a window on a cell that never drew couldn't be closed"
            );
        }
    }

    #[test]
    fn the_keys_he_took_and_gave_back_to_a_cell_not_yet_drawn_type_into_it() {
        let (gate, script) = dialled("given");
        let mut opened = came_in(&script, (60, 9), Came::Needing);
        let late = Instant::now() + Duration::from_secs(60);
        opened.struck_at(KeyCode::Esc, KeyModifiers::NONE, late);
        opened.pressed_at(KeyCode::Char('i'), late + Duration::from_secs(1));
        // He knows the screen is empty and types at it all the same:
        // the keys are his, and the cell reads the line when it joins.
        typed_at(&mut opened, "mine", late + Duration::from_secs(2));
        std::fs::write(&gate, "").expect("the gate opened");
        let (rows, _) = opened.until("got [");
        let _ = std::fs::remove_file(&gate);
        assert!(
            rows.iter().any(|row| row == "got [mine]"),
            "what he typed once the keys were his didn't reach the cell: {rows:?}"
        );
    }

    #[test]
    fn a_cell_that_first_draws_while_the_keys_are_the_window_s_holds_no_key_of_his() {
        let (gate, script) = dialled("taken");
        let mut opened = came_in(&script, (60, 9), Came::Needing);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(opened.window.modes.mode, Mode::Normal);
        std::fs::write(&gate, "").expect("the gate opened");
        opened.until_drawn();
        let _ = std::fs::remove_file(&gate);
        // Typed the moment it drew: the keys are the window's, so
        // nothing waits on his having read the cell.
        for letter in ":q".chars() {
            opened.pressed_at(KeyCode::Char(letter), Instant::now());
        }
        let key = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let ended = opened.window.hear(Told::Terminal(key, Instant::now()));
        assert_eq!(
            ended.expect("it hears"),
            Some(Ended::Left),
            "the window's own keys were held as a cell's are when it first draws"
        );
    }

    #[test]
    fn a_key_the_terminal_held_heard_after_the_first_draw_shortens_no_half_second() {
        let mut opened = came_in(ONCE, (60, 9), Came::Needing);
        opened.until_drawn();
        let drew = Instant::now();
        let began = drew.checked_sub(Duration::from_secs(60));
        let began = began.expect("a clock a minute old");
        // Held by the terminal from as the window began, on a start
        // that took a minute, and heard only after the cell drew.
        opened.pressed_at(KeyCode::Char('y'), began);
        // What's typed as the cell draws is still typed at a screen
        // he can't have read.
        typed_at(&mut opened, "ino", drew);
        assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
        typed_at(&mut opened, "iyes", drew + Duration::from_secs(60));
        let (rows, _) = opened.until("got [");
        assert!(
            rows.iter().any(|row| row == "got [yes]"),
            "the half second was counted from before the cell drew: {rows:?}"
        );
    }

    #[test]
    fn what_a_join_writes_that_draws_nothing_leaves_the_cell_unread() {
        let (gate, script) = dialled("silent");
        // As a join's own program sets its terminal up before its
        // session draws: a mode set, which shows nothing.
        let script = format!("printf '\\033[?2004h'; {script}");
        let mut opened = came_in(&script, (60, 9), Came::Needing);
        let pasting = alacritty_terminal::term::TermMode::BRACKETED_PASTE;
        let started = Timed::start();
        while !opened.window.joined.mode().contains(pasting) {
            assert!(
                started.within(PATIENCE),
                "the cell never set its mode: it {}",
                started.said(PATIENCE)
            );
            opened.hears_for(Duration::from_millis(100));
        }
        // The screen has the mode a moment before the window hears
        // that the cell wrote.
        for _ in 0..3 {
            opened.hears_for(Duration::from_millis(100));
        }
        assert!(
            opened.window.unread,
            "a mode set was taken for a cell he could read"
        );
        typed_at(&mut opened, "ino", Instant::now() + Duration::from_secs(60));
        assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
        std::fs::write(&gate, "").expect("the gate opened");
        opened.until_drawn();
        let _ = std::fs::remove_file(&gate);
        typed_at(&mut opened, "iyes", Instant::now() + Duration::from_secs(1));
        let (rows, _) = opened.until("got [");
        assert!(
            rows.iter().any(|row| row == "got [yes]"),
            "what was typed at a screen still empty reached the cell: {rows:?}"
        );
    }

    #[test]
    fn the_line_says_typing_is_dropped_until_a_cell_not_yet_drawn_shows() {
        let (gate, script) = dialled("said");
        let mut opened = came_in(&script, (100, 9), Came::Needing);
        let waits = "typing is dropped until Gate on a Room shows \u{b7} \
                     Esc takes the keys";
        // The keys are the window's in name only: the line names
        // Normal, and the row under it says that nothing typed does
        // anything yet.
        let line = opened.rows()[7].clone();
        assert!(names_normal(&line), "{line:?}");
        assert_eq!(under(&opened), waits);
        // Once he takes the keys nothing waits, and the line says who
        // needs him as it does in Normal.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let line = opened.rows()[7].clone();
        assert_eq!(
            line,
            format!("NOR{}W 1", " ".repeat(94)),
            "the line says a wait in Normal"
        );
        opened.press(KeyCode::Char('i'), KeyModifiers::NONE);
        assert_eq!(
            at_right(&opened.rows()[7]),
            "W 1",
            "the line says a wait that is over"
        );
        std::fs::write(&gate, "").expect("the gate opened");
        opened.until("ready");
        let _ = std::fs::remove_file(&gate);
    }

    #[test]
    fn the_line_says_the_wait_in_a_window_as_wide_as_a_terminal_opens_and_in_half_of_one() {
        let dropped = "typing is dropped until Gate on a Room shows";
        let whole = format!("{dropped} \u{b7} Esc takes the keys");
        // Eighty squares is what a terminal opens at; sixty has room
        // for what he must know and not for the key.
        for (columns, said) in [(80, whole.as_str()), (60, dropped)] {
            let opened = came_in("sleep 30", (columns, 9), Came::Needing);
            assert_eq!(
                under(&opened),
                said,
                "the wait as said in {columns} squares"
            );
        }
        // A long name is cut, so the words about typing are never
        // the part that's shed, nor at eighty squares the key: it's
        // the only way out of a join that never draws. A name with no
        // word to cut at is said to the last square it may have.
        let worded = "A Name Far Too Long to Be Said Whole on a Narrow Line";
        let unbroken = "a-name-far-too-long-to-be-said-whole-on-any-line";
        for (columns, long, begins, ends) in [
            (
                80,
                unbroken,
                "a-name-far\u{2026}",
                "on-any-line shows \u{b7} Esc takes the keys",
            ),
            (60, unbroken, "a-name-far\u{2026}", "on-any-line shows"),
            (60, worded, "A Name Far", "\u{2026} shows"),
        ] {
            let mut opened = came_in("sleep 30", (columns, 9), Came::Needing);
            let renamed = json!([says("GATE01", long, "moving")]);
            let heard = Told::Node(Heard::Answer(json!({"changed": renamed})));
            opened.window.hear(heard).expect("it hears");
            let line = under(&opened);
            assert!(
                line.starts_with(&format!("typing is dropped until {begins}"))
                    && line.ends_with(ends),
                "a long name left the line of {columns} squares saying {line:?}"
            );
        }
        // A terminal that can't tell Shift+Escape from Escape is named
        // the longer chord it delivers, and the name gives it the room.
        let mut opened = came_in("sleep 30", (80, 9), Came::Needing);
        opened.window.leaves = chords::leaving(false);
        let renamed = json!([says("GATE01", unbroken, "moving")]);
        let heard = Told::Node(Heard::Answer(json!({"changed": renamed})));
        opened.window.hear(heard).expect("it hears");
        let line = under(&opened);
        assert_eq!(
            line,
            "typing is dropped until a-nam\u{2026}y-line shows \u{b7} \
             Ctrl+\\ Ctrl+N takes the keys",
            "the longer chord left the line saying something else"
        );
        // In Insert it's the chord the line names after the mode.
        let mut opened = opened_in("sleep 30", (80, 9));
        opened.gives();
        opened.window.leaves = chords::leaving(false);
        let line = opened.rows()[7].clone();
        assert!(
            at_left(&line).starts_with("INS Ctrl+\\ Ctrl+N normal"),
            "the line in Insert says {line:?}"
        );
    }

    #[test]
    fn the_line_says_the_wait_no_longer_once_the_cell_has_drawn() {
        let (gate, script) = dialled("shown");
        let mut opened = came_in(&script, (100, 9), Came::Needing);
        assert!(
            under(&opened).contains("typing is dropped until Gate on a Room shows"),
            "the wait isn't said before the cell draws: {:?}",
            opened.rows()
        );
        std::fs::write(&gate, "").expect("the gate opened");
        opened.until_drawn();
        let _ = std::fs::remove_file(&gate);
        assert_eq!(
            at_right(&opened.rows()[7]),
            "W 1",
            "the line says a wait that is over"
        );
    }

    #[test]
    fn alt_n_inside_a_cell_opens_the_next_that_needs_him_with_the_keys_the_window_s() {
        let mut opened = opened_in(ONCE, (60, 15));
        opened.until("ready");
        opened.gives();
        let pressed = Instant::now() + Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, pressed);
        assert_eq!(
            opened.asked(),
            ["join MIRROR"],
            "the chord asked for no cell"
        );
        said_in_normal(&opened, "opening The Mirror Builds");
        opened.hears_joined("MIRROR", TWICE);
        opened.until("the mirror");
        shows_in_normal(&opened, "MIRROR");
        // Nothing typed reaches the cell opened until he gives it the
        // keys: a Return here would answer what he hasn't read.
        let read = pressed + Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, read);
        said_in_normal(&opened, "no other cell needs you");
        assert_eq!(
            opened.asked(),
            [""; 0],
            "the chord asked the node of no cell"
        );
        opened.pressed_at(KeyCode::Char('i'), read + Duration::from_secs(1));
        typed_at(&mut opened, "x", read + Duration::from_secs(2));
        typed_at(&mut opened, "y", read + Duration::from_secs(3));
        opened.until("got [x][y]");
    }

    #[test]
    fn alt_n_goes_on_from_a_cell_he_didn_t_name_that_has_yet_to_draw() {
        let mut opened = came_in("sleep 30", (60, 15), Came::Needing);
        let late = Instant::now() + Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, late);
        assert_eq!(
            opened.asked(),
            ["join MIRROR"],
            "the chord was nobody's at a cell with nothing drawn"
        );
        assert_eq!(opened.window.modes.mode, Mode::Normal);
    }

    /// What the line under a window fourteen rows high says at its
    /// right while the keys are the cell's.
    fn at_rest(opened: &Opened) -> String {
        at_right(&opened.rows()[13]).to_owned()
    }

    #[test]
    fn next_goes_round_to_no_cell_it_was_just_refused_and_the_line_counts_it_still() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let mut opened = opened_in(ONCE, (60, 15));
        opened.until("ready");
        opened.gives();
        assert_eq!(at_rest(&opened), "W 1");
        let pressed = Instant::now() + Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, pressed);
        assert_eq!(opened.asked(), ["join MIRROR"], "the chord asked for it");
        opened.hears_refused("MIRROR");
        // Pressed again with nothing of his between, it goes round to
        // no cell it was just refused: the node is asked nothing.
        opened.struck_at(chord.0, chord.1, pressed + Duration::from_secs(60));
        assert_eq!(
            opened.asked(),
            [""; 0],
            "next asked again for the one cell that had just refused"
        );
        said_in_normal(&opened, "can't open any other cell that needs you");
        // With the keys the cell's again the mirror is counted still:
        // it needs him, whether or not it could be opened.
        opened.pressed_at(KeyCode::Char('i'), pressed + Duration::from_secs(120));
        assert_eq!(at_rest(&opened), "W 1");
        // The key still asks, and a cell that opens is shut no more.
        opened.struck_at(chord.0, chord.1, pressed + Duration::from_secs(180));
        assert_eq!(opened.asked(), ["join MIRROR"], "he asked for it anew");
        opened.hears_joined("MIRROR", TWICE);
        opened.until("the mirror");
        assert_eq!(
            opened.window.shut, [""; 0],
            "a cell that opened is still held to be one that can't"
        );
    }

    #[test]
    fn next_asks_again_for_a_cell_refused_once_he_has_pressed_any_other_key() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let mut opened = opened_in(ONCE, (60, 15));
        opened.until("ready");
        let mut at = Instant::now() + Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, at);
        assert_eq!(opened.asked(), ["join MIRROR"], "the chord asked for it");
        opened.hears_refused("MIRROR");
        // Escape in Normal does nothing the window acts on, and is
        // something else he did all the same: the cell may open now.
        at += Duration::from_secs(60);
        opened.pressed_at(KeyCode::Esc, at);
        at += Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, at);
        assert_eq!(
            opened.asked(),
            ["join MIRROR"],
            "next asked nothing after another key of his"
        );
        opened.hears_refused("MIRROR");
        // A key let go is nothing he did, and the leader pressed
        // before its n is no other key: asked for by the two, the
        // cell just refused isn't asked for again.
        at += Duration::from_secs(60);
        let let_go =
            KeyEvent::new_with_kind(KeyCode::Esc, KeyModifiers::NONE, KeyEventKind::Release);
        let heard = Told::Terminal(Event::Key(let_go), at);
        opened.window.hear(heard).expect("it hears");
        opened.pressed_at(KeyCode::Char(' '), at);
        opened.pressed_at(KeyCode::Char('n'), at);
        assert_eq!(
            opened.asked(),
            [""; 0],
            "the leader's n asked again for the cell that had just refused"
        );
        said_in_normal(&opened, "can't open any other cell that needs you");
    }

    #[test]
    fn next_says_none_needs_him_once_the_cell_it_was_refused_needs_him_no_more() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let mut opened = opened_in(ONCE, (60, 15));
        opened.until("ready");
        let pressed = Instant::now() + Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, pressed);
        assert_eq!(opened.asked(), ["join MIRROR"], "the chord asked for it");
        opened.hears_refused("MIRROR");
        let moving = json!([says("MIRROR", "The Mirror Builds", "moving")]);
        let heard = Told::Node(Heard::Answer(json!({"changed": moving})));
        opened.window.hear(heard).expect("it hears");
        opened.struck_at(chord.0, chord.1, pressed + Duration::from_secs(60));
        assert_eq!(
            opened.asked(),
            [""; 0],
            "next asked for a cell that needs nothing"
        );
        said_in_normal(&opened, "no other cell needs you");
    }

    /// An instant of the day the window under test reads the time on,
    /// as the waits keep one.
    fn since(time: &str) -> String {
        format!("2026-12-08T{time}.000000000")
    }

    #[test]
    fn the_waits_are_asked_as_who_needs_him_changes_and_the_list_is_laid_by_them() {
        let mut opened = opened_in(ONCE, (80, 15));
        opened.until("ready");
        opened.gives();
        // What it opened on was read before it opened.
        assert_eq!(opened.read(), [""; 0], "it asked for waits it was given");
        assert_eq!(at_rest(&opened), "W 1");
        let more = [
            says("GATE01", "Gate on a Room", "needs-you"),
            says("NEARBY", "lanes Are Woven", "needs-you"),
        ];
        node_says(&mut opened, &more);
        assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY"]);
        // The line counts all three, which no answer of the node's
        // on how long each has waited changes.
        let others = "W 3";
        assert_eq!(at_rest(&opened), others);
        // A turn taken begins no wait and ends none.
        let turn = [json!({"key": "cell:MIRROR",
            "usage": {"last_turn": "2026-12-08T11:59:00.000Z"}})];
        node_says(&mut opened, &turn);
        assert_eq!(opened.read(), [""; 0], "a turn taken asked for the waits");
        let (mirror, gate, lanes) = (since("09:30:00"), since("10:00:00"), since("11:48:30"));
        let three = [
            ("MIRROR", &*mirror),
            ("GATE01", &*gate),
            ("NEARBY", &*lanes),
        ];
        opened.waits(&three);
        assert_eq!(at_rest(&opened), others);
        // A cell that titles itself anew has waited no less.
        let titled = [json!({"key": "cell:MIRROR",
            "title": "\u{3c0} - The Mirror Built - world"})];
        node_says(&mut opened, &titled);
        assert_eq!(opened.read(), [""; 0], "a title asked for the waits");
        assert_eq!(at_rest(&opened), others);
        // He answers the gate and it comes to need him again: the wait
        // read for it ended, so the three aren't read until the node
        // says since when it has waited now, though they are the
        // three the waits held were read for.
        node_says(&mut opened, &[says("GATE01", "Gate on a Room", "quiet")]);
        assert_eq!(opened.read(), ["MIRROR NEARBY"]);
        assert_eq!(at_rest(&opened), "W 2");
        node_says(
            &mut opened,
            &[says("GATE01", "Gate on a Room", "needs-you")],
        );
        assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY"]);
        assert_eq!(at_rest(&opened), others);
        opened.waits(&three);
        assert_eq!(at_rest(&opened), others);
        // Another comes to need him. An answer for the three asked
        // before is old, and one that gives nothing leaves them unread
        // and is asked for again as the cells next change.
        let before = cells::wants(&opened.window.held);
        node_says(&mut opened, &[says("ZONES1", "Zones Open", "needs-you")]);
        assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY ZONES1"]);
        let now = cells::wants(&opened.window.held);
        for answered in [
            Answered::Waited(before, Some(Waits::new())),
            Answered::Waited(now, None),
        ] {
            opened.window.hear(Told::Reach(answered)).expect("it hears");
            assert_eq!(at_rest(&opened), "W 4");
        }
        node_says(&mut opened, &turn);
        assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY ZONES1"]);
        let zones = since("08:00:00");
        let four = [three[0], three[1], three[2], ("ZONES1", &*zones)];
        opened.waits(&four);
        assert_eq!(at_rest(&opened), "W 4");
        // The list is in the order they have waited, each row saying
        // how long.
        opened.finds();
        let rows = opened.rows();
        let first = rows.iter().position(|row| row.contains("Zones Open"));
        let first = first.expect("the one that has waited longest is listed");
        let listed = [
            ("Zones Open", "4 h  ZONES1"),
            ("The Mirror Built", "2 h  MIRROR"),
            ("Gate on a Room", "2 h  GATE01"),
            ("lanes Are Woven", "11 min  NEARBY"),
        ];
        for (row, (name, waited)) in rows[first..].iter().zip(listed) {
            assert!(
                row.contains(name) && row.trim_end().ends_with(waited),
                "{row:?} isn't {name}, waited {waited}"
            );
        }
    }

    #[test]
    fn a_finder_floated_before_the_waits_are_read_says_so_and_is_laid_by_them_once_they_are() {
        let mut opened = opened_in(ONCE, (80, 15));
        opened.until("ready");
        let more = [
            says("GATE01", "Gate on a Room", "needs-you"),
            says("NEARBY", "lanes Are Woven", "needs-you"),
        ];
        node_says(&mut opened, &more);
        opened.finds();
        let row = |opened: &Opened, name: &str| -> (usize, String) {
            let rows = opened.rows();
            let at = rows.iter().position(|row| row.contains(name));
            let at = at.unwrap_or_else(|| panic!("no row lists {name}"));
            (at, rows[at].trim_end().to_owned())
        };
        let three = [
            ("lanes Are Woven", "NEARBY"),
            ("Gate on a Room", "GATE01"),
            ("The Mirror Builds", "MIRROR"),
        ];
        for (name, address) in three {
            let (_, said) = row(&opened, name);
            assert!(
                said.ends_with(&format!("not read yet  {address}")),
                "{said:?} says a wait, or nothing, of one not read"
            );
        }
        // The node answers under the list: the lanes have waited
        // longest and the mirror least, which by name is last too, so
        // by name alone the gate would be first.
        let (lanes, gate, mirror) = (since("09:00:00"), since("10:00:00"), since("11:00:00"));
        opened.waits(&[
            ("NEARBY", &*lanes),
            ("GATE01", &*gate),
            ("MIRROR", &*mirror),
        ]);
        let (first, _) = row(&opened, three[0].0);
        for (below, ((name, address), waited)) in
            three.into_iter().zip(["3 h", "2 h", "1 h"]).enumerate()
        {
            let (at, said) = row(&opened, name);
            assert_eq!(at, first + below, "{name} isn't where its wait puts it");
            assert!(
                said.ends_with(&format!("{waited}  {address}")),
                "{said:?} doesn't say {name} waited {waited}"
            );
        }
        // The gate is answered and comes to need him again under the
        // list: the wait read for it ended, so its row says none of
        // it, and the rows whose waits go on say them still.
        node_says(&mut opened, &[says("GATE01", "Gate on a Room", "quiet")]);
        node_says(
            &mut opened,
            &[says("GATE01", "Gate on a Room", "needs-you")],
        );
        for (name, waited) in [
            ("Gate on a Room", "not read yet  GATE01"),
            ("lanes Are Woven", "3 h  NEARBY"),
        ] {
            let (_, said) = row(&opened, name);
            assert!(said.ends_with(waited), "{said:?} isn't {name}, {waited}");
        }
    }

    #[test]
    fn next_goes_to_the_cell_that_has_waited_longest_and_on_round_them() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        opened.until("ready");
        let more = [
            says("GATE01", "Gate on a Room", "needs-you"),
            says("NEARBY", "lanes Are Woven", "needs-you"),
            says("ZONES1", "Zones Open", "needs-you"),
        ];
        node_says(&mut opened, &more);
        // By name they go the gate, the lanes, the mirror, the zones;
        // the lanes have waited longest and the mirror least, and the
        // zones' session says no time.
        let (lanes, gate, mirror) = (since("09:00:00"), since("10:00:00"), since("11:00:00"));
        opened.waits(&[
            ("NEARBY", &*lanes),
            ("GATE01", &*gate),
            ("MIRROR", &*mirror),
        ]);
        let goes = |opened: &mut Opened, next: &str| {
            opened.leads('n');
            assert_eq!(opened.asked(), [format!("join {next}")]);
            opened.hears_joined(next, &format!("echo at {next}; sleep 30"));
            opened.until(&format!("at {next}"));
        };
        // From the gate, shown, on to the mirror, the one that says no
        // time and round to the lanes.
        for next in ["MIRROR", "ZONES1", "NEARBY", "GATE01"] {
            goes(&mut opened, next);
        }
        // He answers the gate, which then waits no more: from it next
        // goes to the one that has waited longest, not on to the mirror,
        // nor to the zones for being named after it.
        node_says(&mut opened, &[says("GATE01", "Gate on a Room", "quiet")]);
        opened.waits(&[("NEARBY", &*lanes), ("MIRROR", &*mirror)]);
        goes(&mut opened, "NEARBY");
    }

    #[test]
    fn next_goes_round_those_that_need_him_and_the_line_counts_the_others_over_each() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let mut opened = opened_in(ONCE, (60, 15));
        opened.until("ready");
        opened.gives();
        // Three need him, this one among them. By name they go Gate on
        // a Room, Lanes Are Woven, The Mirror Builds; by address, or as
        // the node holds them, the mirror comes before the lanes.
        let more = json!([
            says("GATE01", "Gate on a Room", "needs-you"),
            says("NEARBY", "lanes Are Woven", "needs-you"),
        ]);
        let heard = Told::Node(Heard::Answer(json!({"changed": more})));
        opened.window.hear(heard).expect("it hears");
        // None says since when it has waited, so by name they go.
        opened.waits(&[]);
        let others = "W 3";
        assert_eq!(at_rest(&opened), others);
        let mut at = Instant::now();
        for (place, next) in [(2, "NEARBY"), (3, "MIRROR")] {
            at += Duration::from_secs(60);
            opened.struck_at(chord.0, chord.1, at);
            assert_eq!(
                opened.asked(),
                [format!("join {next}")],
                "next from the place before {place}"
            );
            opened.hears_joined(next, &format!("echo at {next}; sleep 30"));
            opened.until(&format!("at {next}"));
            at += Duration::from_secs(60);
            opened.pressed_at(KeyCode::Char('i'), at);
            assert_eq!(
                at_rest(&opened),
                others,
                "the others said over {next}, which next went on to"
            );
        }
    }

    #[test]
    fn a_cell_that_needs_him_says_what_it_asks_as_it_is_opened_until_his_next_key() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let mut opened = opened_in(ONCE, (80, 15));
        opened.until("ready");
        opened.gives();
        // Two others need him: the lanes ask in words, over two lines,
        // and the mirror says nothing of what it asks.
        let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
        lanes["asks"] = json!("Weave them now,\nor after the gate?");
        node_says(&mut opened, &[lanes]);
        opened.waits(&[]);
        let mut at = Instant::now() + Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, at);
        assert_eq!(opened.asked(), ["join NEARBY"]);
        opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
        opened.until("at NEARBY");
        said_in_normal(&opened, "Weave them now, or after the gate?");
        // It's a note: his next key has read it, and the line says
        // what it says of the cells again.
        at += Duration::from_secs(60);
        opened.pressed_at(KeyCode::Char('i'), at);
        assert_eq!(at_rest(&opened), "W 2");
        // A cell whose ask the node holds no words for says none.
        at += Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, at);
        assert_eq!(opened.asked(), ["join MIRROR"]);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        let line = &opened.rows()[13];
        assert!(in_normal(&opened), "the keys aren't the window's: {line:?}");
        assert_eq!(at_right(line), "W 2");
    }

    /// The page the looks of `looks_at_the_plan` point at.
    const PLAN: &str = "https://tern.example/plan";

    /// What the node says its sessions point him at: each by its
    /// key, a look at the plan that offers the choices beside it.
    fn looks_at_the_plan(said: &[(&str, &Value)]) -> Told {
        let wants = |choices: &Value| {
            let look = json!({"title": "A look", "target": PLAN});
            json!({"kind": "look", "since": "2026-12-08T11:00:00Z",
                "ask": {"look": look, "choices": choices, "raised": 2}})
        };
        let session =
            |(key, choices): &(&str, &Value)| json!({"key": key, "wants": wants(choices)});
        Told::Reach(Answered::Lines(Some(said.iter().map(session).collect())))
    }

    /// What was handed to the desktop's opener since last asked.
    fn opened_for_him(opened: &Opened) -> Vec<String> {
        opened.browsed.try_iter().map(|open| open.target).collect()
    }

    /// A window his opener serves, and a time for its keys.
    fn on_a_desk() -> (Opened, Instant) {
        let mut opened = opened_in(ONCE, (80, 15));
        opened.until("ready");
        opened.gives();
        opened.window.opener = Some("opens-it");
        (opened, Instant::now() + Duration::from_secs(60))
    }

    #[test]
    fn next_tells_the_look_it_comes_to_that_he_saw_it_and_g_x_opens_what_it_points_at() {
        let (mut opened, mut at) = on_a_desk();
        let seen = json!([{"value": "seen"}]);
        // The mirror needs him: next shows it, and asks the node what
        // its sessions point him at, which no list is open to ask.
        let _ = opened.gathers();
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
        assert_eq!(opened.asked(), ["join MIRROR"]);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        assert_eq!(opened.gathers(), 1, "what it points at wasn't asked");
        // Its look asks only to be seen and he came to it: its
        // session is told he saw it. A key that only goes on opens
        // nothing, and the line says the pair that does.
        let its_look = looks_at_the_plan(&[("session:s2", &seen)]);
        opened.window.hear(its_look).expect("it hears");
        let none = "a key that goes on opened a page";
        assert_eq!(opened_for_him(&opened), [""; 0], "{none}");
        let answer = answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
            raised: Some(2),
            picked: None,
        };
        let by = "The Mirror Builds".to_owned();
        let told: Vec<Tell> = opened.lowered.try_iter().collect();
        assert_eq!(told, [Tell { answer, by }], "its session wasn't told");
        let opens = format!("g x opens {PLAN}");
        notes(&opened, &["Look: A look", &opens]);
        // What the node says again tells nothing more: he came once.
        let its_look = looks_at_the_plan(&[("session:s2", &seen)]);
        opened.window.hear(its_look).expect("it hears");
        assert_eq!(
            opened.lowered.try_iter().count(),
            0,
            "one coming, told twice"
        );
        // How telling it went is said, and the pair still.
        let (by, went) = ("The Mirror Builds".to_owned(), Ok(()));
        let lowered = answer::Lowered {
            by,
            went,
            picked: None,
        };
        let heard = Told::Opened(Pointed::Seen(lowered));
        opened.window.hear(heard).expect("it hears");
        notes(&opened, &["The Mirror Builds is told you saw it", &opens]);
        // His `g x` hands the page to the opener, as Return on its
        // row would; its session, told already, is told no more.
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        assert_eq!(opened_for_him(&opened), [PLAN], "g x opened something else");
        notes(&opened, &[&format!("opening {PLAN}")]);
        let ended = opener::Opened {
            target: PLAN.to_owned(),
            went: Ok(()),
        };
        let heard = Told::Opened(Pointed::Page(ended));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(opened.lowered.try_iter().count(), 0, "told twice he saw it");
        // In a cell next came to for no look, the pair says so and
        // what lists every cell's.
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
        opened.hears_joined("GATE01", "echo at GATE01; sleep 30");
        opened.until("at GATE01");
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        notes(&opened, &["no look to open here", ":Looks lists them"]);
        assert_eq!(opened_for_him(&opened), [""; 0], "another cell's opened");
    }

    #[test]
    fn next_tells_no_look_that_asks_nor_another_cell_s_nor_one_he_went_on_from() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let (mut opened, mut at) = on_a_desk();
        let (mirror, gate) = ("session:s2", "session:s1");
        let seen = json!([{"value": "seen"}]);
        let told = |opened: &Opened| opened.lowered.try_iter().count();
        // A look that offers him a choice is his to answer, and one
        // another cell points him at is read there: next tells
        // neither, and the pair opens the one this cell asks of.
        opened.struck_at(chord.0, chord.1, at);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        let picks = json!([{"value": "keep"}, {"value": "drop"}]);
        let others = looks_at_the_plan(&[(mirror, &picks), (gate, &seen)]);
        opened.window.hear(others).expect("it hears");
        assert_eq!(
            told(&opened),
            0,
            "a look that asks, or another cell's, was told"
        );
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        assert_eq!(opened_for_him(&opened), [PLAN], "its own that asks");
        // Going back to the cell before is a road to it as next is,
        // and asks the node what that cell points him at.
        let _ = opened.gathers();
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
        assert_eq!(opened.asked(), ["join MIRROR", "join GATE01"]);
        opened.hears_joined("GATE01", "echo at GATE01; sleep 30");
        opened.until("at GATE01");
        let unasked = "going back asked nothing of what its cell points at";
        assert_eq!(opened.gathers(), 1, "{unasked}");
        // Once he has gone on by the time the node answers, the cell
        // he left is told nothing: the one he went on to is the one
        // he is in, and its look is the one he came to.
        at += Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, at);
        opened.hears_joined("MIRROR", "echo at MIRROR again; sleep 30");
        opened.until("at MIRROR again");
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
        opened.hears_joined("GATE01", "echo at GATE01 last; sleep 30");
        opened.until("at GATE01 last");
        let late = looks_at_the_plan(&[(mirror, &seen), (gate, &seen)]);
        opened.window.hear(late).expect("it hears");
        let whom: Vec<String> = opened.lowered.try_iter().map(to).collect();
        assert_eq!(whom, ["GATE01"], "the cell he left, or not the one shown");
        assert_eq!(opened_for_him(&opened), [""; 0], "and something opened");
    }

    // Joel came to a cell whose look was a picture with three
    // choices and pressed `g x`, which opened nothing (12 December
    // 2026; the day before: "i also want to mmmake sure that I can
    // ultimately engage with things whether through the luancher,
    // the portal or otherwise"). A look that asks is his to answer
    // and is told nothing; what it points at opens by the same
    // pair, and the line says so and what answers it.
    #[test]
    fn a_look_that_asks_is_said_as_he_comes_to_its_cell_and_g_x_opens_it_and_tells_nobody() {
        let (mut opened, mut at) = on_a_desk();
        let told = |opened: &Opened| opened.lowered.try_iter().count();
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        let picks = json!([{"value": "keep"}, {"value": "drop"}]);
        let asks = looks_at_the_plan(&[("session:s2", &picks)]);
        opened.window.hear(asks).expect("it hears");
        let opens = format!("g x opens {PLAN} · :Looks answers it");
        notes(&opened, &["Look: A look", &opens]);
        assert_eq!(told(&opened), 0, "a look that asks was told he saw it");
        assert_eq!(opened_for_him(&opened), [""; 0], "coming to it opened it");
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        assert_eq!(opened_for_him(&opened), [PLAN], "g x opened nothing");
        // Opened, it still waits on his answer: nobody is told.
        let ended = Pointed::Page(opener::Opened {
            target: PLAN.to_owned(),
            went: Ok(()),
        });
        opened.window.hear(Told::Opened(ended)).expect("it hears");
        assert_eq!(
            told(&opened),
            0,
            "opening a look that asks told its session"
        );
        // One another cell asks of him is said and opened in its own.
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
        opened.hears_joined("GATE01", "echo at GATE01; sleep 30");
        opened.until("at GATE01");
        let others = looks_at_the_plan(&[("session:s2", &picks)]);
        opened.window.hear(others).expect("it hears");
        let said = opened.window.modes.note.clone().unwrap_or_default();
        let named = said.iter().any(|line| line.starts_with("Look:"));
        assert!(!named, "another cell's look is said here: {said:?}");
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        notes(&opened, &["no look to open here", ":Looks lists them"]);
        assert_eq!(opened_for_him(&opened), [""; 0], "another cell's opened");
    }

    // WCJQSG as his steward, 12 December 2026: where a cell holds
    // more looks than one, the newest he hasn't answered is the
    // one said and opened, whatever it asks.
    #[test]
    fn the_newest_look_a_cell_waits_on_is_the_one_said_and_opened_whatever_it_asks() {
        let (mut opened, mut at) = on_a_desk();
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        let look = |id: &str, minute: u8, choices: Value| {
            json!({"id": id, "title": format!("The {id}"), "kind": "page",
            "target": format!("https://tern.example/{id}"), "state": "waiting",
            "asks": choices != json!([]), "choices": choices, "raised": 2,
            "at": format!("2026-12-08T11:{minute:02}:00Z")})
        };
        let picks = json!([{"label": "Keep It"}, {"label": "Roll It Back"}]);
        let looks = [look("plan", 20, json!([])), look("map", 30, picks)];
        let session = json!({"key": "session:s2", "presence": {"looks": looks}});
        let heard = Told::Reach(Answered::Lines(Some(vec![session])));
        opened.window.hear(heard).expect("it hears");
        let opens = "g x opens https://tern.example/map · :Looks answers it";
        notes(&opened, &["Look: The map", opens]);
        let told = opened.lowered.try_iter().count();
        assert_eq!(told, 0, "the older, behind one that asks, was told");
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        let map = "https://tern.example/map";
        assert_eq!(opened_for_him(&opened), [map], "not the newest");
    }

    /// The address of the cell whose session a look's answer tells.
    fn to(tell: Tell) -> String {
        tell.answer.address
    }

    // WCJQSG as his steward, 12 December 2026, on Joel's words of
    // the day before, which name no key ("i visit this, 20 times,
    // and it doesn't go away"): every road he goes to a cell by
    // tells its look he saw it, as the key to the next does, so
    // which key clears one is nothing he has to remember.
    #[test]
    fn every_road_he_goes_to_a_cell_by_tells_its_look_he_saw_it_once() {
        let (mut opened, _) = on_a_desk();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let seen = json!([{"value": "seen"}]);
        let (mirror, gate) = ("session:s2", "session:s1");
        let told = |opened: &Opened| opened.lowered.try_iter().map(to).collect::<Vec<_>>();
        let opens = format!("g x opens {PLAN}");
        // The cell the window opened on was no going of his.
        assert_eq!(opened.gathers(), 0, "its start asked of a look");
        // A cell he names.
        runs(&mut opened, "e MIRROR");
        asked_for_and_shown(&mut opened, "MIRROR");
        assert_eq!(opened.gathers(), 1, ":e asked nothing of its cell's look");
        let its_look = looks_at_the_plan(&[(mirror, &seen), (gate, &seen)]);
        opened.window.hear(its_look).expect("it hears");
        assert_eq!(told(&opened), ["MIRROR"], "by :e");
        notes(&opened, &["Look: A look", &opens]);
        // The cell he was in before.
        opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
        asked_for_and_shown(&mut opened, "GATE01");
        assert_eq!(opened.gathers(), 1, "going back asked nothing");
        let its_look = looks_at_the_plan(&[(mirror, &seen), (gate, &seen)]);
        opened.window.hear(its_look).expect("it hears");
        assert_eq!(told(&opened), ["GATE01"], "by going back");
        notes(&opened, &["Look: A look", &opens]);
        // A buffer by its number, where the node still lists the
        // look its session was told of: one look is told once, and
        // `g x` opens it still.
        runs(&mut opened, "b 2");
        asked_for_and_shown(&mut opened, "MIRROR");
        assert_eq!(opened.gathers(), 1, ":b asked nothing of its cell's look");
        let its_look = looks_at_the_plan(&[(mirror, &seen), (gate, &seen)]);
        opened.window.hear(its_look).expect("it hears");
        assert_eq!(told(&opened), [""; 0], "one look, told twice");
        opened.type_in("gx");
        assert_eq!(opened_for_him(&opened), [PLAN], "g x opened nothing");
        // The buffer after it.
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, "GATE01");
        assert_eq!(opened.gathers(), 1, ":bn asked nothing of its cell's look");
        // A look whose session couldn't be told stays the node's to
        // list, and his next coming to its cell tells it again.
        let lowered = answer::Lowered {
            by: "The Mirror Builds".to_owned(),
            went: Err("the node isn't answering".to_owned()),
            picked: None,
        };
        let heard = Told::Opened(Pointed::Seen(lowered));
        opened.window.hear(heard).expect("it hears");
        runs(&mut opened, "bp");
        asked_for_and_shown(&mut opened, "MIRROR");
        let its_look = looks_at_the_plan(&[(mirror, &seen), (gate, &seen)]);
        opened.window.hear(its_look).expect("it hears");
        assert_eq!(told(&opened), ["MIRROR"], "an untold look, left untold");
    }

    // A buffer shown because the session before it ended is no
    // road he went by: he pressed nothing, so nothing is asked and
    // no look is told he saw it.
    #[test]
    fn a_buffer_shown_where_a_session_ended_asks_nothing_of_its_look() {
        let mut opened = on_rooms_that_end_with(0);
        let _ = opened.gathers();
        opened.window.joined.write(b"\n".to_vec());
        opened.until("opening Gate on a Room");
        opened.hears_joined("GATE01", "echo the gate again; sleep 30");
        opened.until("the gate again");
        assert_eq!(opened.gathers(), 0, "a session's end asked for a look");
    }

    #[test]
    fn next_tells_a_look_read_in_the_cell_it_comes_to_that_he_saw_it() {
        let (mut opened, at) = on_a_desk();
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        // Its look is at its own window, which nothing here opens:
        // it is read in the cell next has just shown, so its session
        // is told at once, as Return on its row tells it.
        let look = json!({"id": "of-s2", "at": "2026-12-08T11:00:00Z", "title": "Its window",
            "kind": "terminal", "target": "s2", "state": "waiting"});
        let says = json!({"key": "session:s2", "presence": {"looks": [look]}});
        let heard = Told::Reach(Answered::Lines(Some(vec![says])));
        opened.window.hear(heard).expect("it hears");
        assert_eq!(
            opened.browsed.try_iter().count(),
            0,
            "its window was opened"
        );
        let told: Vec<Tell> = opened.lowered.try_iter().collect();
        let whom = |tell: &Tell| (tell.answer.address.clone(), tell.by.clone());
        let mirror = ("MIRROR".to_owned(), "The Mirror Builds".to_owned());
        assert_eq!(
            told.iter().map(whom).collect::<Vec<_>>(),
            [mirror],
            "untold"
        );
        // Nothing here opens it, so no pair is kept to.
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        notes(&opened, &["no look to open here", ":Looks lists them"]);
    }

    // The line said "g x opens it" of every look next came for:
    // of a page it named no address before he pressed, and where
    // no opener serves the window it said the pair opens what the
    // pair only says.
    #[test]
    fn next_says_of_a_look_no_opener_serves_that_g_x_says_where_it_is() {
        let (mut opened, mut at) = on_a_desk();
        opened.window.opener = None;
        let seen = json!([{"value": "seen"}]);
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        let its_look = looks_at_the_plan(&[("session:s2", &seen)]);
        opened.window.hear(its_look).expect("it hears");
        assert_eq!(opened.lowered.try_iter().count(), 1, "its session untold");
        notes(&opened, &["Look: A look", "g x says where it is"]);
        // The pair says the address whole, and hands it to nothing.
        at += Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
        opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
        notes(&opened, &[PLAN]);
        assert_eq!(opened_for_him(&opened), [""; 0], "with no opener");
    }

    #[test]
    fn an_ask_writes_none_of_its_control_characters_to_his_terminal() {
        let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
        let mut opened = opened_in(ONCE, (80, 15));
        opened.until("ready");
        opened.gives();
        // The words are another machine's, and a session's to write:
        // an escape that clears, a bell, the one-byte start of a
        // sequence and a return to the row's start among them.
        let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
        lanes["asks"] = json!("\u{1b}[2J\u{7}Weave\u{9b}31m them\rnow?");
        node_says(&mut opened, &[lanes]);
        opened.waits(&[]);
        opened.struck_at(chord.0, chord.1, Instant::now() + Duration::from_secs(60));
        opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
        opened.until("at NEARBY");
        // What's left of each is its letters, which are words.
        said_in_normal(&opened, "[2JWeave31m themnow?");
        assert_eq!(opened.rows()[0], "at NEARBY", "the ask cleared the cell");
    }

    #[test]
    fn what_s_typed_as_a_window_opens_with_the_finder_over_a_cell_is_nobody_s() {
        let before = Instant::now();
        let mut opened = came_in(ONCE, (60, 15), Came::Listed);
        // Return would give the cell under the float the keys, and the
        // letters would narrow the list he hasn't read.
        typed_at(&mut opened, "no", before);
        assert_eq!(
            opened.window.modes.mode,
            Mode::Find(String::new()),
            "what was typed before the finder could be read was the finder's"
        );
        // What's typed once he could have read it is the finder's.
        let later = Instant::now() + Duration::from_secs(60);
        opened.pressed_at(KeyCode::Char('g'), later);
        assert_eq!(opened.window.modes.mode, Mode::Find("g".to_owned()));
    }

    #[test]
    fn what_the_terminal_held_as_the_reading_started_is_read_as_then_and_the_rest_as_now() {
        let began = Instant::now();
        let mut held = true;
        let mut read = Vec::new();
        // Two things waited as the reading started, then nothing did,
        // and what waits after that was typed after it.
        for (waiting, after) in [(true, 1), (true, 2), (false, 3), (true, 4)] {
            let now = began + Duration::from_secs(after);
            let at = read_at(&mut held, waiting, began, now);
            read.push(at.duration_since(began).as_secs());
        }
        assert_eq!(
            read,
            [0, 0, 3, 4],
            "what was typed ahead and what was typed after aren't told apart"
        );
    }

    #[test]
    fn what_s_typed_as_a_window_opens_on_a_cell_he_named_is_his_from_the_first_key() {
        let before = Instant::now();
        let mut opened = came_in(ONCE, (60, 9), Came::Named);
        opened.until("ready");
        // He named the cell, so nothing waits on his reading it: the
        // keys are Normal's, whose i gives the cell the rest.
        typed_at(&mut opened, "ino", before);
        let (rows, _) = opened.until("got [");
        assert!(rows.iter().any(|row| row == "got [no]"), "{rows:?}");
    }

    #[test]
    fn a_smaller_window_gives_the_cell_a_smaller_room() {
        let mut opened = opened("trap 'stty size' WINCH; stty size; while :; do sleep 1; done");
        opened.until("7 60");
        opened.gives();
        opened
            .window
            .hear(Told::Terminal(Event::Resize(50, 7), Instant::now()))
            .expect("it hears");
        opened.until("5 50");
        let frame = opened.window.frame();
        assert_eq!((frame.columns, frame.rows), (50, 7));
        assert_eq!(frame.row_text(5), format!("INS{}W 1", " ".repeat(44)));
        assert_eq!(frame.row_text(6), "", "the row under the line");
    }

    #[test]
    fn normal_mode_is_named_stands_a_block_on_the_cell_and_closes_by_colon_q() {
        let mut opened = opened("printf 'one two'; sleep 30");
        opened.until("one two");
        // While the keys are the cell's the line names that.
        opened.gives();
        assert_eq!(at_left(&opened.rows()[7]), "INS");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let frame = opened.window.frame();
        // Normal is named as every mode is, in three capitals.
        assert_eq!(at_left(&frame.row_text(7)), "NOR");
        assert_eq!(at_right(&frame.row_text(7)), "W 1");
        // His editor's Normal over a terminal: a block that doesn't
        // blink, standing where the cell's own cursor was.
        let stands = Caret {
            column: 7,
            row: 0,
            shape: Shape::Block,
            blinks: false,
        };
        assert_eq!(frame.caret, Some(stands), "normal stands no block");
        opened.press(KeyCode::Char(':'), KeyModifiers::NONE);
        opened.press(KeyCode::Char('q'), KeyModifiers::NONE);
        let frame = opened.window.frame();
        // Nor over a command, whose colon says where the keys go.
        assert_eq!(at_left(&frame.row_text(7)), "CMD");
        assert_eq!(frame.row_text(8), ":q");
        // The row was the window's before he typed: the cell is the
        // size it was, and nothing it shows moved.
        assert_eq!(opened.window.joined.size().rows, 7, "the cell was resized");
        assert_eq!(frame.row_text(0), "one two");
        assert_eq!(
            frame.caret.map(|caret| (caret.column, caret.row)),
            Some((2, 8)),
            "the caret isn't after what's typed"
        );
        assert_eq!(
            opened.press(KeyCode::Enter, KeyModifiers::NONE),
            Some(Ended::Left)
        );
    }

    #[test]
    fn a_join_that_ends_by_itself_ends_the_window_with_its_code() {
        let mut opened = opened("echo first; echo going; exit 3");
        let started = Timed::start();
        loop {
            if let Ok(told) = opened.told.recv_timeout(Duration::from_millis(100))
                && let Some(ended) = opened.window.hear(told).expect("it hears")
            {
                assert_eq!(
                    ended,
                    Ended::Went {
                        code: Some(3),
                        said: "first; going".to_owned()
                    }
                );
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
        // Telling keys apart and a key's release, as kitty's protocol
        // numbers the two: 1 and 2.
        let written = String::from_utf8_lossy(&opened.window.out).into_owned();
        assert!(
            written.contains("\u{1b}[>3u"),
            "the ask never reached the terminal: {written:?}"
        );
        assert_eq!(opened.window.cell.standing, Standing::Moving);
    }

    impl Opened {
        /// Hears what the cell says until the window has written
        /// `wanted` to its terminal, and gives everything written.
        fn until_written(&mut self, wanted: &str) -> String {
            let started = Timed::start();
            loop {
                let window = &self.window;
                let written = [&window.out[..], &window.aside[..]].concat();
                let written = String::from_utf8_lossy(&written).into_owned();
                if written.contains(wanted) {
                    return written;
                }
                assert!(
                    started.within(PATIENCE),
                    "{wanted:?} never reached the terminal: {written:?}: it {}",
                    started.said(PATIENCE)
                );
                if let Ok(told) = self.told.recv_timeout(Duration::from_millis(100)) {
                    self.window.hear(told).expect("it hears");
                }
            }
        }
    }

    #[test]
    fn a_cell_that_asked_for_kitty_s_keys_is_typed_to_in_them() {
        // It asks to be told keys apart, then says the seven bytes it
        // reads after the escape's own. Its echo is off before it
        // says it asked: left to the read, a key pressed between the
        // two was said back by the terminal as well.
        let script = "stty -echo; printf '\\033[>1u'; printf asked; IFS= read -r -s -n 7 key; \
            printf ' got%s' \"${key#?}\"; sleep 30";
        let mut opened = opened(script);
        opened.until("asked");
        opened.gives();
        opened.press(KeyCode::Enter, KeyModifiers::SHIFT);
        let (rows, _) = opened.until("got");
        assert_eq!(
            rows[0], "asked got[13;2u",
            "Shift+Return wasn't spelt apart"
        );
    }

    impl Opened {
        /// Has the mouse do `kind` at the fifth column of a row, as the
        /// window's terminal says it.
        fn points(&mut self, kind: MouseEventKind, row: u16) {
            let mouse = MouseEvent {
                kind,
                column: 4,
                row,
                modifiers: KeyModifiers::NONE,
            };
            let pointed = Told::Terminal(Event::Mouse(mouse), Instant::now());
            let ended = self.window.hear(pointed).expect("it hears");
            assert_eq!(ended, None, "{kind:?} ended the window");
        }
    }

    /// A cell that asks its terminal for the mouse as pi does, and
    /// says each `long` bytes it's sent after their escape's own: a
    /// wheel at a column and a row under ten is ten bytes long, and a
    /// button there nine.
    fn pointed_at(long: usize) -> String {
        format!(
            "stty -echo; printf '\\033[?1000h\\033[?1006h'; printf asked; \
            while IFS= read -r -s -n {long} sent; do printf ' got%s' \"${{sent#?}}\"; done"
        )
    }

    #[test]
    fn a_wheel_scrolls_a_cell_s_own_lines_and_the_keys_are_the_window_s() {
        let mut opened = opened("seq 40; echo ready; sleep 30");
        opened.until("ready");
        opened.points(MouseEventKind::ScrollUp, 2);
        assert_eq!(
            opened.window.joined.back(),
            3,
            "the wheel didn't scroll three lines back"
        );
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "lines scrolled back are read with the cell's keys"
        );
        opened.points(MouseEventKind::ScrollDown, 2);
        assert_eq!(
            opened.window.joined.back(),
            0,
            "the wheel didn't scroll on to the newest"
        );
    }

    #[test]
    fn a_wheel_over_a_cell_that_asked_for_the_mouse_is_sent_to_it_where_it_turned() {
        let mut opened = opened(&pointed_at(10));
        opened.until("asked");
        opened.gives();
        opened.points(MouseEventKind::ScrollUp, 2);
        let (rows, _) = opened.until("got");
        assert_eq!(rows[0], "asked got[<64;5;3M", "the wheel wasn't the cell's");
        // The window's own line is under the cell's last row, where a
        // wheel turned on it is read as turned.
        opened.points(MouseEventKind::ScrollDown, 7);
        let (rows, _) = opened.until("7M");
        assert_eq!(
            rows[0], "asked got[<64;5;3M got[<65;5;7M",
            "a wheel on the window's line wasn't turned on the cell's last row"
        );
        assert_eq!(opened.window.modes.mode, Mode::Cell, "the keys moved");
        assert_eq!(opened.window.joined.back(), 0, "the window scrolled too");
    }

    #[test]
    fn a_button_on_the_window_s_own_line_is_nobody_s() {
        let mut opened = opened(&pointed_at(9));
        opened.until("asked");
        opened.gives();
        let left = MouseEventKind::Down(MouseButton::Left);
        opened.points(left, 7);
        opened.points(left, 1);
        let (rows, _) = opened.until("got");
        assert_eq!(
            rows[0], "asked got[<0;5;2M",
            "the cell wasn't sent the button pressed on it alone"
        );
    }

    #[test]
    fn the_left_button_pressed_over_a_cell_in_normal_puts_the_block_under_it() {
        // A cell that asked for the mouse, as pi does: the keys the
        // window's, the button is too, and the cell is sent nothing.
        let mut opened = opened(&format!("printf 'one two\\nthree\\n'; {}", pointed_at(9)));
        opened.until("asked");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let left = MouseEventKind::Down(MouseButton::Left);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        opened.points(left, 0);
        assert_eq!(stands(&opened), (4, 0), "the block isn't where he pressed");
        opened.points(left, 1);
        assert_eq!(stands(&opened), (4, 1), "nor on the row under it");
        // What was selected is put out, on the screen as in the modes.
        opened.type_in("v");
        assert!(opened.window.joined.selects(), "v selected nothing");
        opened.points(left, 0);
        assert!(!opened.window.joined.selects(), "a click left it lit");
        assert_eq!(stands(&opened), (4, 0), "the block didn't go with it");
        opened.points(left, 1);
        // On the window's own line the button is nobody's.
        opened.points(left, 7);
        assert_eq!(stands(&opened), (4, 1), "the window's line moved it");
        assert_eq!(opened.window.modes.mode, Mode::Normal, "the keys moved");
        // The keys the cell's again, a button is the cell's, and it
        // was told of none of those.
        opened.type_in("i");
        opened.points(left, 1);
        let (rows, _) = opened.until("got");
        assert_eq!(rows[2], "asked got[<0;5;2M", "the cell heard a click");
    }

    #[test]
    fn the_terminal_is_asked_for_the_mouse_and_for_drags_once_the_cell_asks_for_them() {
        let script = "printf first; read -r go; printf '\\033[?1002h'; printf asked; sleep 30";
        let mut opened = opened(script);
        opened.until("first");
        opened.gives();
        opened.window.draw().expect("it draws");
        let written = String::from_utf8_lossy(&opened.window.out).into_owned();
        for asks in ["\u{1b}[?1000h", "\u{1b}[?1006h"] {
            assert!(
                written.contains(asks),
                "the window's terminal wasn't asked {asks:?}: {written:?}"
            );
        }
        assert!(
            !written.contains("\u{1b}[?1002h"),
            "drags were asked for a cell that asked for none: {written:?}"
        );
        // What it has asked already it doesn't ask with each frame.
        let drawn = opened.window.out.len();
        opened.window.draw().expect("it draws");
        let again = String::from_utf8_lossy(&opened.window.out[drawn..]).into_owned();
        assert!(
            !again.contains("\u{1b}[?1000h"),
            "the mouse was asked for again with nothing changed: {again:?}"
        );
        let drawn = opened.window.out.len();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("asked");
        opened.window.draw().expect("it draws");
        let written = String::from_utf8_lossy(&opened.window.out[drawn..]).into_owned();
        assert!(
            written.contains("\u{1b}[?1002h"),
            "the cell's drags were never asked of the terminal: {written:?}"
        );
    }

    #[test]
    fn normal_s_block_goes_over_the_cell_by_vim_s_keys_and_a_count_and_i_gives_it_up() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        let rests = opened.window.frame().caret;
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            assert_eq!(
                (caret.shape, caret.blinks),
                (Shape::Block, false),
                "Normal's cursor is no steady block"
            );
            (caret.column, caret.row)
        };
        assert_eq!(stands(&opened), (4, 2), "it starts where the cell's was");
        for (typed, wanted) in [
            ("2k", (4, 0)),
            ("0e", (2, 0)),
            ("j$", (9, 1)),
            ("bh", (5, 1)),
        ] {
            opened.type_in(typed);
            assert_eq!(stands(&opened), wanted, "{typed} went elsewhere");
        }
        // A count that waits for its key is said nowhere, as his
        // editor says none with its `showcmd` off.
        opened.type_in("3");
        assert_eq!(under(&opened), "", "a count that waits is said");
        opened.type_in("l");
        assert_eq!(stands(&opened), (8, 1), "3l went elsewhere");
        assert_eq!(under(&opened), "", "a count spent is said");
        // The keys the cell's again, the cursor is the cell's own.
        opened.type_in("i");
        assert_eq!(opened.window.frame().caret, rests);
    }

    /// The squares of the cell a search has lit, each by its column
    /// and row. The window here has no theme to light them from, so
    /// each is drawn with its own colours swapped.
    fn lit(opened: &Opened) -> Vec<(u16, u16)> {
        let frame = opened.window.frame();
        let squares = (0..7).flat_map(|row| (0..frame.columns).map(move |column| (column, row)));
        squares
            .filter(|(column, row)| frame.get(*column, *row).style.looks.has(Looks::INVERSE))
            .collect()
    }

    #[test]
    fn what_he_typed_too_long_to_say_back_is_cut_and_not_left_unsaid() {
        let mut opened = opened("printf 'one two\\ntwo one\\none end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Each note is wider than a row of 60 columns: left unsaid,
        // Return would seem a key the portal hadn't taken.
        let cases = [
            (
                "/the gate that builds on a room was never here",
                "E486: Pattern not found: the gate that builds on a room was\u{2026}",
            ),
            (
                "/a(nd a pattern too long to be read as one where it is said",
                "Not a pattern: a(nd a pattern too long to be read as one\u{2026}",
            ),
            (
                ":write the whole of this screen down to a file somewhere",
                "E492: Not an editor command: write the whole of this screen\u{2026}",
            ),
            (
                ":q and then a good deal more than fits on so narrow a line",
                "E488: Trailing characters: and then a good deal more than\u{2026}",
            ),
        ];
        for (typed, said) in cases {
            opened.type_in(typed);
            opened.press(KeyCode::Enter, KeyModifiers::NONE);
            assert_eq!(under(&opened), said, "{typed}");
        }
        // Where it has the room it's said whole, as his editor says it.
        let mut wide = opened_in("echo ready; sleep 30", (100, 9));
        wide.until("ready");
        wide.press(KeyCode::Esc, KeyModifiers::NONE);
        wide.type_in(cases[0].0);
        wide.press(KeyCode::Enter, KeyModifiers::NONE);
        let whole = "E486: Pattern not found: the gate that builds on a room was never here";
        assert_eq!(under(&wide), whole);
    }

    /// Neovim's own word on what it says of a slip: each line the
    /// keys typed, a tab, and the message it then held, read from
    /// Neovim 0.12.6 with no configuration and the keys fed as typed.
    const REFUSALS: &str = include_str!("modes/refusals.neovim.txt");

    #[test]
    fn a_slip_over_a_cell_is_said_in_neovim_s_own_letters() {
        let neovim = |keys: &str| {
            let of = |line: &'static str| line.strip_prefix(keys)?.strip_prefix('\t');
            let said = REFUSALS.lines().find_map(of);
            said.unwrap_or_else(|| panic!("no line of the file is of {keys}"))
        };
        // A buffer no number has, and one no name answers.
        let mut among = among_turns();
        buffered(&mut among, &["MIRROR", "NEARBY"]);
        let lines = [
            ("b 9", ":b<Space>9<CR>"),
            ("b zebra", ":b<Space>zebra<CR>"),
            ("bd zebra", ":bd<Space>zebra<CR>"),
        ];
        for (line, keys) in lines {
            runs(&mut among, line);
            said_in_normal(&among, neovim(keys));
            // And nothing after it, as his editor says nothing more.
            notes(&among, &[neovim(keys)]);
        }
        // No buffer before this one, and a count no buffer has, which
        // that key says otherwise than `:b` does.
        let mut opened = opened("printf 'one two\\ntwo one\\none end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        for (count, keys) in [("", "<C-^>"), ("9", "9<C-^>")] {
            opened.type_in(count);
            opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
            assert_eq!(under(&opened), neovim(keys), "{keys}");
        }
        // A mark not set, nothing sought before, and a pattern the
        // cell holds nowhere.
        for keys in ["'a", "y'a", "n"] {
            opened.type_in(keys);
            assert_eq!(under(&opened), neovim(keys), "{keys}");
        }
        opened.type_in("/zz");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(under(&opened), neovim("/zz<CR>"), "/zz");
        assert_eq!(REFUSALS.lines().count(), 16, "a line no case reads");
    }

    #[test]
    fn normal_searches_the_cell_as_vim_does_and_says_of_it_what_vim_would() {
        let mut opened = opened("printf 'one two\\ntwo one\\none end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        let from = stands(&opened);
        // What's typed is under the line with the caret, and each
        // match of it shows as it's typed.
        opened.type_in("/tw");
        assert_eq!(at_left(&opened.rows()[7]), "CMD");
        assert_eq!(opened.rows()[8], "/tw");
        assert_eq!(stands(&opened), (3, 8), "the caret isn't after it");
        assert_eq!(lit(&opened), [(4, 0), (5, 0), (0, 1), (1, 1)]);
        // Escape gives the search up: nothing lit, the cursor back.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!((stands(&opened), lit(&opened)), (from, vec![]));
        // Return keeps it, and going round an end is said as Vim says.
        opened.type_in("/tw");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(stands(&opened), (4, 0));
        // The line's right says the place, as his editor's line says
        // it there, and the row under it what it notes.
        let round = "search hit BOTTOM, continuing at TOP";
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 2"));
        assert_eq!(under(&opened), round);
        opened.type_in("n");
        assert_eq!(stands(&opened), (0, 1));
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 2"));
        assert_eq!(
            opened.rows()[7].find("search hit"),
            None,
            "it went round no end"
        );
        opened.type_in("N");
        assert_eq!(stands(&opened), (4, 0));
        opened.type_in("N");
        let round = "search hit TOP, continuing at BOTTOM";
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 2"));
        assert_eq!(under(&opened), round);
        // A count goes that many matches on, and says the end a step
        // of it went round.
        opened.type_in("2n");
        assert_eq!(stands(&opened), (0, 1));
        let round = "search hit BOTTOM, continuing at TOP";
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 2"));
        assert_eq!(under(&opened), round, "a count");
        // What matches nothing leaves the cursor and says so.
        opened.type_in("?zz");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(stands(&opened), (0, 1));
        assert_eq!(under(&opened), "E486: Pattern not found: zz");
        // `:noh` puts the matches out until the pattern is sought again.
        opened.type_in("?tw");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(lit(&opened).len(), 4);
        opened.type_in(":noh");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(lit(&opened), vec![]);
        assert_eq!(
            opened.rows()[7].find(" of "),
            None,
            "put out, a place is said"
        );
        opened.type_in("n");
        assert_eq!(lit(&opened).len(), 4);
    }

    #[test]
    fn a_count_before_capital_g_or_g_g_goes_to_the_line_of_that_number_in_its_column() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive\\nsix seven'; sleep 30");
        opened.until("seven");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        // Normal first stands a square past the cell's last letter.
        assert_eq!(stands(&opened), (9, 3));
        // The count waits with the g, neither said, and the pair
        // goes to the line of that number in the cursor's column.
        opened.type_in("2g");
        assert_eq!(under(&opened), "", "2 g was said while it waits");
        opened.type_in("g");
        assert_eq!(stands(&opened), (9, 1), "2 g g");
        // On a shorter line it's on the last letter, and a longer one
        // after gives the column back.
        opened.type_in("3G");
        assert_eq!(stands(&opened), (3, 2), "3 G");
        opened.type_in("4G");
        assert_eq!(stands(&opened), (8, 3), "4 G");
        // Past the last line it's the last the screen has, as G alone.
        opened.type_in("99G");
        assert_eq!(stands(&opened), (0, 6), "99 G");
        opened.type_in("1G");
        assert_eq!(stands(&opened), (6, 0), "1 G");
        opened.type_in("G");
        assert_eq!(stands(&opened), (0, 6), "G");
        opened.type_in("gg");
        assert_eq!(stands(&opened), (6, 0), "g g");
    }

    #[test]
    fn star_and_hash_seek_the_word_under_the_cursor_and_say_where_none_is() {
        let mut opened = opened("printf 'one two\\ntones one\\n\\none end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        // Past the last word of its line there's none to seek, said
        // as his editor says it.
        opened.type_in("*");
        assert_eq!(under(&opened), "E348: No string under cursor");
        assert_eq!((stands(&opened), lit(&opened)), ((7, 3), vec![]));
        // On a word it's sought whole: the one in tones isn't lit.
        opened.type_in("bb*");
        assert_eq!(stands(&opened), (0, 0));
        let round = "search hit BOTTOM, continuing at TOP";
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 3"));
        assert_eq!(under(&opened), round);
        assert_eq!(lit(&opened).len(), 9);
        assert!(!lit(&opened).contains(&(1, 1)), "a part of tones is lit");
        // A count goes that many on, # goes back, and n goes on as #.
        opened.type_in("2*");
        assert_eq!(stands(&opened), (0, 3));
        opened.type_in("#");
        assert_eq!(stands(&opened), (6, 1));
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 3"));
        opened.type_in("n");
        assert_eq!(stands(&opened), (0, 0));
    }

    #[test]
    fn a_word_star_or_hash_sought_is_recalled_on_the_search_line_as_his_editor_writes_it() {
        let mut opened = opened("printf 'one two\\ntones one\\n\\none end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        let recalled = |opened: &mut Opened, line: &str| {
            opened.type_in(line);
            opened.press(KeyCode::Up, KeyModifiers::NONE);
            opened.rows()[8].clone()
        };
        // Past the last word of its line nothing was sought, so
        // there is nothing to recall.
        opened.type_in("*");
        assert_eq!(recalled(&mut opened, "/"), "/");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The word `*` sought is written with its ends marked, as
        // Neovim 0.12.6 keeps it, and sought so from the line: the
        // one in tones is passed over.
        opened.type_in("bb*");
        assert_eq!(stands(&opened), (0, 0));
        assert_eq!(recalled(&mut opened, "/"), r"/\<one\>");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!((stands(&opened), under(&opened)), ((6, 1), String::new()));
        // After g the word is kept bare, and is the newest: `#`
        // keeps as `*` does.
        opened.type_in("g#");
        assert_eq!(stands(&opened), (1, 1));
        assert_eq!(recalled(&mut opened, "?"), "?one");
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(opened.rows()[8], r"?\<one\>");
    }

    #[test]
    fn what_star_sought_of_a_selection_is_recalled_on_the_search_line_and_sought_as_written() {
        let mut opened = opened("printf 'a.b axb\\na.b end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        // The last line's a.b selected: `*` goes round to the first
        // line's, and what it sought is kept as Neovim 0.12.6 writes
        // it, after its mark for letter for letter.
        opened.type_in("0v2l*");
        assert_eq!(stands(&opened), (0, 0));
        opened.type_in("/");
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(opened.rows()[8], r"/\Va.b");
        // Sought from the line its dot is a dot: axb is passed over.
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!((stands(&opened), under(&opened)), ((0, 1), String::new()));
        // More than one line sought nothing, so nothing newer is
        // kept.
        opened.type_in("Vk*?");
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(opened.rows()[8], r"?\Va.b");
    }

    #[test]
    fn star_while_selecting_seeks_what_s_selected_and_ends_the_selection() {
        let mut opened = opened("printf 'one two\\ntones one\\n\\none end'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        let ended = |opened: &Opened| {
            opened.window.modes.selects().is_none() && !opened.window.joined.selects()
        };
        // The first two letters of the last line's `one`: sought on
        // from them and round, and found in `tones` too.
        opened.type_in("bbvl*");
        assert_eq!(stands(&opened), (0, 0));
        assert!(ended(&opened), "* left the selection standing");
        let round = "search hit BOTTOM, continuing at TOP";
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 4"));
        assert_eq!(under(&opened), round);
        opened.type_in("n");
        assert_eq!(stands(&opened), (1, 1));
        // `#` seeks them back, after a count that many.
        opened.type_in("vl2#");
        assert_eq!(stands(&opened), (0, 3));
        assert!(ended(&opened), "# left the selection standing");
        // More than one line isn't sought, and the line says so.
        opened.type_in("Vk*");
        assert_eq!(under(&opened), "can't search for more than one line");
        assert_eq!(stands(&opened), (0, 2));
        assert!(ended(&opened), "* over two lines left them selected");
    }

    #[test]
    fn f_and_t_wait_for_a_letter_and_go_to_it_on_the_line_and_semicolon_goes_again() {
        let mut opened = opened("printf 'one two one\\na.b.c x'; sleep 30");
        // Not the x alone, which the line's own «next» holds.
        opened.until("c x");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        opened.type_in("k0");
        assert_eq!(stands(&opened), (0, 0));
        // The key waits with its count, and neither is said.
        opened.type_in("2f");
        assert_eq!(under(&opened), "", "2 f was said while it waits");
        assert_eq!(stands(&opened), (0, 0));
        opened.type_in("o");
        assert_eq!(stands(&opened), (8, 0));
        assert_ne!(under(&opened), "2f");
        // Again the other way, and the same way past the line's last.
        opened.type_in(",");
        assert_eq!(stands(&opened), (6, 0));
        opened.type_in(";;");
        assert_eq!(stands(&opened), (8, 0));
        // Up to a letter while selecting, the selection standing, and
        // again past the one the cursor then stands beside.
        opened.type_in("0vt.");
        assert_eq!(stands(&opened), (0, 0));
        opened.type_in("jt.");
        assert_eq!(stands(&opened), (0, 1));
        opened.type_in(";");
        assert_eq!(stands(&opened), (2, 1));
        assert_eq!(opened.window.modes.selects(), Some(Span::Letters));
    }

    #[test]
    fn percent_goes_to_a_bracket_s_other_end_and_after_a_count_that_far_down_the_lines() {
        let mut opened = opened("printf 'f(a,\\n  [b],\\n  c) x'; sleep 30");
        // Not the x alone, which the line's own «next» holds.
        opened.until("c) x");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        opened.type_in("0");
        assert_eq!(stands(&opened), (0, 2));
        opened.type_in("%");
        assert_eq!(stands(&opened), (1, 0));
        opened.type_in("%");
        assert_eq!(stands(&opened), (3, 2));
        // After a count it's the key to that percent of the lines,
        // the column kept, and says nothing once it's spent.
        opened.type_in("1%");
        assert_eq!(stands(&opened), (3, 0));
        assert_ne!(under(&opened), "1");
        // While selecting it takes the selection's end.
        opened.type_in("0v%");
        assert_eq!(stands(&opened), (3, 2));
        assert_eq!(opened.window.modes.selects(), Some(Span::Letters));
    }

    #[test]
    fn normal_scrolls_back_through_what_the_cell_said_and_g_returns_to_its_newest() {
        let script = "i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; sleep 30";
        let mut opened = opened(script);
        let (rows, _) = opened.until("line 30");
        assert_eq!(rows[5], "line 30", "the cell's newest isn't at its foot");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
        let frame = opened.window.frame();
        assert_eq!(
            frame.row_text(5),
            "line 27",
            "half a screen back is 3 of 7 rows"
        );
        assert!(
            frame.row_text(7).contains("3 lines back"),
            "the line doesn't say how far back: {:?}",
            frame.row_text(7)
        );
        opened.press(KeyCode::Char('e'), KeyModifiers::CONTROL);
        assert_eq!(
            opened.window.frame().row_text(5),
            "line 28",
            "Ctrl+E goes on a line"
        );
        opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
        opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
        assert_eq!(opened.window.frame().row_text(0), "line 1", "gg is the top");
        opened.press(KeyCode::Char('G'), KeyModifiers::SHIFT);
        assert_eq!(
            opened.window.frame().row_text(5),
            "line 30",
            "G is the newest"
        );
    }

    /// The line's left, where a mode is named, and what's first at its right, before
    /// the counts: how much is selected or which match the cursor is on,
    /// where his editor's line says them.
    fn sides(line: &str) -> (&str, &str) {
        let right = at_right(line);
        let first = right.split_once("  ").map_or(right, |(first, _)| first);
        (at_left(line), first)
    }

    #[test]
    fn g_v_selects_again_what_was_last_selected_on_the_cell_or_the_line_says_why_not() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gv");
        assert_eq!(under(&opened), "nothing selected here yet");
        assert_eq!(lit(&opened), vec![], "it lit something all the same");
        // One by letters that Escape ended, from wherever he's gone.
        opened.type_in("2k0vej");
        let was = lit(&opened);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("jgv");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "2 lines"));
        assert_eq!(lit(&opened), was);
        // The keys move the end the cursor was at.
        opened.type_in("k");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "3 characters"));
        // One by lines that y ended is by lines again, over what the
        // copy left lit.
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("jygv");
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "2 lines"));
        assert_eq!(lit(&opened).len(), 8 + 11);
        // And Escape ends it as it ends any.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(at_left(&opened.rows()[7]), "NOR");
        assert_eq!(lit(&opened), vec![], "ended, it's lit still");
    }

    #[test]
    fn y_and_a_mark_s_key_copies_up_to_the_mark_and_says_why_where_there_s_none() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let wrote = |opened: &Opened, before: usize| {
            String::from_utf8_lossy(&opened.window.aside[before..]).into_owned()
        };
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        // With no such place nothing is copied and why is said.
        let before = opened.window.aside.len();
        opened.type_in("y'a");
        assert_eq!(under(&opened), "E20: Mark not set");
        opened.type_in("y``");
        assert_eq!(under(&opened), "no jump made here yet");
        let nothing = wrote(&opened, before);
        assert!(!nothing.contains("\u{1b}]52;"), "copied: {nothing:?}");
        // The keys from the second line's second letter, with the
        // last line's third marked, and what the clipboard is handed
        // after them in OSC 52: "hree four", a line's end and "fi"
        // by a backtick, the last two lines whole by a quote, and
        // from the first line to where `gg` jumped from the first
        // two. Before the mark the cursor stays where it is.
        opened.type_in("0llmak0l");
        let copies = [
            ("y`a", "aHJlZSBmb3VyCmZp", (1, 1)),
            ("y'a", "dGhyZWUgZm91cgpmaXZlCg==", (1, 1)),
            ("ggy''", "b25lIHR3bwp0aHJlZSBmb3VyCg==", (1, 0)),
        ];
        for (keys, copied, rests) in copies {
            let before = opened.window.aside.len();
            opened.type_in(keys);
            let wrote = wrote(&opened, before);
            let asked = format!("\u{1b}]52;c;{copied}\u{1b}\\");
            assert!(wrote.contains(&asked), "{keys} wrote {wrote:?}");
            assert_eq!(stands(&opened), rests, "after {keys}");
            assert!(!lit(&opened).is_empty(), "{keys} lit nothing");
            assert_eq!(sides(&opened.rows()[7]).0, "NOR", "the mode after {keys}");
        }
        // Up to the square he stands on there's nothing, which is said.
        let before = opened.window.aside.len();
        opened.type_in("mby`b");
        let nothing = wrote(&opened, before);
        assert!(!nothing.contains("\u{1b}]52;"), "copied: {nothing:?}");
        assert_eq!(under(&opened), "nothing there to yank");
    }

    /// The row the cursor is on, by the line a V lights.
    fn lit_row(opened: &mut Opened) -> Option<u16> {
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        let row = lit(opened).first().map(|(_, row)| *row);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        row
    }

    #[test]
    fn m_and_a_letter_names_the_cursor_s_place_and_a_quote_and_the_letter_goes_back_to_it() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("'a");
        assert_eq!(under(&opened), "E20: Mark not set");
        opened.type_in("makk");
        assert_eq!(lit_row(&mut opened), Some(0));
        opened.type_in("'a");
        assert_eq!(lit_row(&mut opened), Some(2));
        // Going to it was a jump, from the first line.
        opened.type_in("``");
        assert_eq!(lit_row(&mut opened), Some(0));
        // And with a mark's key after it, m keeps where he is as one.
        opened.type_in("jm'k''");
        assert_eq!(lit_row(&mut opened), Some(1));
    }

    #[test]
    fn the_keys_through_the_places_jumped_from_go_there_or_the_line_says_why_not() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("''");
        assert_eq!(under(&opened), "no jump made here yet");
        let said = opened.window.modes.note.as_deref().map(<[String]>::len);
        assert_eq!(said, Some(1), "one line of why");
        opened.press(KeyCode::Char('o'), KeyModifiers::CONTROL);
        assert_eq!(under(&opened), "no older place jumped from");
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(under(&opened), "no newer place jumped from");
        // The keys given to the cell take the view to its newest,
        // which is no jump of his.
        opened.type_in("kki");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("``");
        assert_eq!(under(&opened), "no jump made here yet");
        // To the first line is one, and back from it another.
        opened.type_in("gg");
        assert_eq!(lit_row(&mut opened), Some(0));
        opened.type_in("''");
        assert_eq!(lit_row(&mut opened), Some(2));
        opened.press(KeyCode::Char('o'), KeyModifiers::CONTROL);
        assert_eq!(lit_row(&mut opened), Some(0));
        opened.press(KeyCode::Tab, KeyModifiers::NONE);
        assert_eq!(lit_row(&mut opened), Some(2));
        // A selection's end goes where the cursor does.
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.press(KeyCode::Char('o'), KeyModifiers::CONTROL);
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "3 lines"));
    }

    #[test]
    fn v_and_capital_v_select_on_the_cell_as_vim_s_visual_mode_and_the_line_says_how_much() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("2k0v");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"));
        assert_eq!(lit(&opened), [(0, 0)]);
        opened.type_in("e");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "3 characters"));
        assert_eq!(lit(&opened), [(0, 0), (1, 0), (2, 0)]);
        // Onto the next line it's counted in lines, and the first is
        // lit to its end and the square after, as his editor's.
        opened.type_in("j");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "2 lines"), "by lines");
        assert_eq!(lit(&opened).len(), 8 + 3);
        // The other key makes it the other kind where it stands, a
        // search takes its end on, and its own key ends it.
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "2 lines"));
        assert_eq!(lit(&opened).len(), 8 + 11);
        opened.type_in("/five");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "3 lines"));
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 1"));
        opened.type_in(":noh");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(lit(&opened), vec![], "ended, it's lit still");
        // Escape ends one too, and leaves the keys the window's.
        opened.type_in("vk");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "2 lines"), "begun again");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Nothing of it is left on the line: the counts are first again.
        assert_eq!(sides(&opened.rows()[7]), ("NOR", "W 1"));
        assert_eq!(lit(&opened), vec![], "ended, it's lit still");
        // Return, which gives the cell the keys, is refused while one
        // stands; and the command line takes it away.
        opened.type_in("v");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "Return gave them up"
        );
        assert!(opened.window.modes.selects().is_some(), "Return ended it");
        opened.type_in(":");
        assert_eq!(lit(&opened), vec![], "it stands under the command line");
    }

    #[test]
    fn viw_selects_the_word_under_the_cursor_and_types_the_cell_nothing() {
        let mut opened = opened("printf 'on two  ab.cd  five\\nend'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // `viw` is in his hand: its i waits for the object's key,
        // said nowhere as his editor says no key that waits, and the
        // w goes to no cell.
        opened.type_in("k0wvi");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"));
        assert_eq!(under(&opened), "", "the i is said waiting");
        opened.type_in("w");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "3 characters"));
        assert_eq!(lit(&opened), [(3, 0), (4, 0), (5, 0)]);
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "the cell has the keys"
        );
        // A selection by lines is by letters once it takes a word,
        // and a count before the i takes that many, the blanks
        // between two words one of them.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "1 line"));
        opened.type_in("3iw");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "7 characters"));
        assert_eq!(
            lit(&opened),
            (3..10).map(|column| (column, 0)).collect::<Vec<_>>()
        );
        let before = opened.window.aside.len();
        opened.type_in("y");
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        // "two  ab", as the clipboard is handed it.
        assert!(
            wrote.contains("\u{1b}]52;c;dHdvICBhYg==\u{1b}\\"),
            "{wrote:?}"
        );
        // A key that names no object is said not to be here, both
        // keys, and the selection stands.
        opened.type_in("vis");
        let line = opened.rows().swap_remove(7);
        assert_eq!(at_left(&line), "VIS", "it ended");
        assert_eq!(under(&opened), "i s not here", "the row under the line");
    }

    #[test]
    fn vi_bracket_selects_what_the_brackets_hold_and_one_not_there_leaves_it_be() {
        let mut opened = opened("printf 'run (a \"b\" c) now\\nend'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // From the b, what the round brackets hold, and then with
        // them; the bracket is typed to no cell.
        opened.type_in("k0fbvi(");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "7 characters"));
        assert_eq!(
            lit(&opened),
            (5..12).map(|column| (column, 0)).collect::<Vec<_>>()
        );
        opened.type_in("ab");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "9 characters"));
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "the cell has the keys"
        );
        // A quote's are of its line, and take the quotes with a.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("0fbva\"");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "4 characters"));
        assert_eq!(
            lit(&opened),
            (7..11).map(|column| (column, 0)).collect::<Vec<_>>()
        );
        // A selection by lines stays by lines where the screen holds
        // no such bracket, and is by letters once it took one.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("i[");
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "1 line"));
        opened.type_in("i)");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "7 characters"));
    }

    #[test]
    fn vip_selects_the_paragraph_by_lines_and_asked_too_many_leaves_it_be() {
        let mut opened = opened("printf 'one\\ntwo\\n\\nthree\\nend'; sleep 30");
        opened.until("end");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // From the first line its paragraph is two lines, and the
        // selection is by lines once it's taken; the p is typed to
        // no cell.
        opened.type_in("4kvip");
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "2 lines"));
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "the cell has the keys"
        );
        // Over two lines, `ap` goes on over the line that holds
        // nothing and the paragraph after it.
        opened.type_in("ap");
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "5 lines"));
        // Asked more paragraphs than the screen holds, a selection
        // stays what it was, by letters still.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("v9ap");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"));
    }

    #[test]
    fn y_copies_what_s_selected_to_his_clipboard_and_leaves_it_lit_a_moment() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        // Where Normal first stands is a square past the cell's last
        // letter, the line's break: selected, it holds no letter, and
        // `y` takes the line's end alone, as his editor's does.
        opened.type_in("v");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "0 characters"));
        let before = opened.window.aside.len();
        opened.type_in("y");
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        // A line's end alone, as the clipboard is handed it.
        assert!(wrote.contains("\u{1b}]52;c;Cg==\u{1b}\\"), "{wrote:?}");
        opened.type_in("k0lve");
        assert_eq!(stands(&opened), (4, 1));
        let before = opened.window.aside.len();
        let copied = Instant::now();
        opened.pressed_at(KeyCode::Char('y'), copied);
        // His clipboard is asked of the window's terminal, in OSC 52.
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        // "hree", as the clipboard is handed it.
        assert!(wrote.contains("\u{1b}]52;c;aHJlZQ==\u{1b}\\"), "{wrote:?}");
        // Under three lines nothing is said of it, as his editor says
        // nothing, and the cursor is back where what he copied starts.
        let line = opened.rows().swap_remove(7);
        assert_eq!(sides(&line), ("NOR", "W 1"));
        assert_eq!(line.find("yanked"), None, "a copy of a word is said");
        assert_eq!(stands(&opened), (1, 1), "the cursor isn't at its start");
        // What was copied stays lit for the language's moment.
        assert_eq!(lit(&opened), [(1, 1), (2, 1), (3, 1), (4, 1)]);
        let until = copied + language::yank_flash();
        assert_eq!(opened.window.modes.wakes(), Some(until));
        opened.window.hear(Told::Woke(until)).expect("it hears");
        assert_eq!(lit(&opened), vec![], "it's lit past its moment");
        // By lines each goes with its end, and Ctrl+C copies too.
        opened.type_in("gg02j");
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("2k");
        let before = opened.window.aside.len();
        opened.press(KeyCode::Char('c'), KeyModifiers::CONTROL);
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        // "one two\nthree four\nfive\n", as the clipboard is handed it.
        let lines = "\u{1b}]52;c;b25lIHR3bwp0aHJlZSBmb3VyCmZpdmUK\u{1b}\\";
        assert!(wrote.contains(lines), "{wrote:?}");
        assert_eq!(under(&opened), "3 lines yanked");
        assert_eq!(lit(&opened).len(), 8 + 11 + 5);
        assert_eq!(
            stands(&opened),
            (0, 0),
            "the cursor isn't on its first line"
        );
        // A key puts it out sooner, and does what it does: v within
        // the moment selects from the cursor, and not what was copied.
        opened.type_in("v");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"), "v");
        assert_eq!(lit(&opened), [(0, 0)], "v took up what was copied");
    }

    #[test]
    fn y_on_the_break_of_the_screen_s_last_line_copies_nothing_and_says_so() {
        let mut opened = opened("printf '1\\n2\\n3\\n4\\n5\\n6\\nlast'; sleep 30");
        opened.until("last");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The square past the letters of the screen's last line has
        // no line's end after it to take, as the last line of a
        // buffer of his editor's has none: his clipboard is left be.
        opened.type_in("v");
        assert_eq!(sides(&opened.rows()[7]), ("VIS", "0 characters"));
        let before = opened.window.aside.len();
        opened.type_in("y");
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        assert!(
            !wrote.contains("\u{1b}]52;"),
            "nothing was copied: {wrote:?}"
        );
        assert_eq!(under(&opened), "nothing selected to yank");
    }

    #[test]
    fn y_from_normal_copies_an_object_or_lines_with_nothing_selected_and_lights_them_a_moment() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            (caret.column, caret.row)
        };
        let wrote = |opened: &Opened, before: usize| {
            String::from_utf8_lossy(&opened.window.aside[before..]).into_owned()
        };
        opened.type_in("k0ll");
        // Nothing is said of the keys that wait, as his editor says
        // nothing of them, and nothing is selected while they do.
        let before = opened.window.aside.len();
        opened.type_in("yi");
        assert_eq!(under(&opened), "", "y i was said while it waits");
        assert_eq!(lit(&opened), vec![], "y i selected something");
        let copied = Instant::now();
        opened.pressed_at(KeyCode::Char('w'), copied);
        // "three", as the clipboard is handed it, in OSC 52.
        let word = "\u{1b}]52;c;dGhyZWU=\u{1b}\\";
        assert!(
            wrote(&opened, before).contains(word),
            "y i w wrote otherwise"
        );
        // The mode is Normal still, nothing is said of a word, and
        // the cursor is where what he copied starts.
        let line = opened.rows().swap_remove(7);
        assert_eq!(sides(&line), ("NOR", "W 1"));
        assert_eq!(stands(&opened), (0, 1), "the cursor isn't at its start");
        // What was copied is lit for the language's moment.
        assert_eq!(lit(&opened), [(0, 1), (1, 1), (2, 1), (3, 1), (4, 1)]);
        let until = copied + language::yank_flash();
        assert_eq!(opened.window.modes.wakes(), Some(until));
        opened.window.hear(Told::Woke(until)).expect("it hears");
        assert_eq!(lit(&opened), vec![], "it's lit past its moment");
        assert_eq!(sides(&opened.rows()[7]).0, "NOR", "the mode after it");
        // Lines from the cursor's, which stays where it is; of three
        // or more it's said how many, as his editor says it.
        opened.type_in("ggl");
        let before = opened.window.aside.len();
        opened.type_in("3yy");
        // "one two\nthree four\nfive\n", as the clipboard is handed it.
        let lines = "\u{1b}]52;c;b25lIHR3bwp0aHJlZSBmb3VyCmZpdmUK\u{1b}\\";
        assert!(
            wrote(&opened, before).contains(lines),
            "3 y y wrote otherwise"
        );
        assert_eq!(under(&opened), "3 lines yanked");
        assert_eq!(lit(&opened).len(), 8 + 11 + 5);
        assert_eq!(stands(&opened), (1, 0), "y y moved the cursor");
        // Where the screen holds none of what's named, his clipboard
        // is left as it was, which is said, and nothing stays lit.
        let before = opened.window.aside.len();
        opened.type_in("ya\"");
        let after = wrote(&opened, before);
        assert!(
            !after.contains("\u{1b}]52;"),
            "nothing was there: {after:?}"
        );
        assert_eq!(under(&opened), "nothing there to yank");
        assert_eq!(lit(&opened), vec![], "what the last copy lit is lit still");
    }

    #[test]
    fn y_and_a_motion_copies_what_the_key_crosses_and_capital_y_the_lines_selected() {
        let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
        opened.until("five");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("k0ll");
        // The keys, what the clipboard is handed after them in OSC 52,
        // where the cursor then stands and how many squares are lit:
        // "ree ", "ree four", "th", and the last two lines whole.
        let copies = [
            ("yw", "cmVlIA==", (2, 1), 4),
            ("Y", "cmVlIGZvdXI=", (2, 1), 8),
            ("y0", "dGg=", (0, 1), 2),
            ("llvjY", "dGhyZWUgZm91cgpmaXZlCg==", (0, 1), 11 + 5),
        ];
        for (keys, copied, stands, squares) in copies {
            let before = opened.window.aside.len();
            opened.type_in(keys);
            let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
            let asked = format!("\u{1b}]52;c;{copied}\u{1b}\\");
            assert!(wrote.contains(&asked), "{keys} wrote {wrote:?}");
            let caret = opened.window.frame().caret.expect("a cursor is shown");
            assert_eq!((caret.column, caret.row), stands, "after {keys}");
            assert_eq!(lit(&opened).len(), squares, "lit after {keys}");
            assert_eq!(sides(&opened.rows()[7]).0, "NOR", "the mode after {keys}");
        }
        // A motion with nowhere to go copies nothing, which is said.
        opened.type_in("gg");
        let before = opened.window.aside.len();
        opened.type_in("yk");
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        assert!(!wrote.contains("\u{1b}]52;"), "y k wrote {wrote:?}");
        assert_eq!(under(&opened), "nothing there to yank");
    }

    /// A window whose finder lists the mirror, the gate and the rooms,
    /// the keys the list's and the choice on its first row, the
    /// mirror's, with the row of the window that row is on.
    fn over_three_cells() -> (Opened, u16) {
        over_three_cells_in(60)
    }

    /// The same in a window `columns` wide, whose line has the room
    /// to say a note whole.
    fn over_three_cells_in(columns: u16) -> (Opened, u16) {
        let mut opened = opened_in("echo ready; sleep 30", (columns, 25));
        opened.until("ready");
        node_says(&mut opened, &all_turned(10));
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let first = opened.rested_on();
        assert!(
            first.contains("The Mirror Builds"),
            "not the mirror: {first}"
        );
        let top = opened.window.frame().caret.expect("a caret").row;
        (opened, top)
    }

    /// The rows of the finder's list drawn with a look, counted down
    /// from `top`, the row its first is on.
    fn rows_looking(opened: &Opened, top: u16, look: Looks) -> Vec<u16> {
        let frame = opened.window.frame();
        let has = |row: u16| {
            (0..frame.columns).any(|column| frame.get(column, row).style.looks.has(look))
        };
        (top..frame.rows - 1)
            .filter(|row| has(*row))
            .map(|row| row - top)
            .collect()
    }

    /// What the window's terminal was handed since it held `before`
    /// bytes: his clipboard is asked of it there, in OSC 52.
    fn handed_since(opened: &Opened, before: usize) -> String {
        String::from_utf8_lossy(&opened.window.aside[before..]).into_owned()
    }

    /// His clipboard handed the gate's row and the rooms', the last
    /// two of three cells, as they read:
    /// "Gate on a Room  GATE01\nRooms Link to Rooms  ROOMS1\n".
    const LAST_TWO: &str = "\u{1b}]52;c;R2F0ZSBvbiBhIFJvb20gIEdBVEUwMQpSb29tcyBMaW5rIHRv\
        IFJvb21zICBST09NUzEK\u{1b}\\";

    #[test]
    fn d_d_asks_once_naming_the_cell_and_what_stays_and_only_return_closes_it() {
        let (mut opened, _) = over_three_cells_in(160);
        opened.asked();
        // The node has said the mirror's session, which works in a
        // worktree: the ask says what stays as his launcher's does.
        let seen = json!({"presence": {"cwd": "/home/kestrel/work/trees/mirror-1"}});
        let answered = Answered::Seen("MIRROR".to_owned(), Some(seen));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        opened.type_in("dd");
        assert_eq!(
            under(&opened),
            "close The Mirror Builds? \u{b7} its worktree and branch stay \u{b7} it still needs \
             you \u{b7} Return closes it \u{b7} Escape keeps it"
        );
        assert_eq!(opened.closes(), [""; 0], "asking closed it");
        assert!(
            opened.rested_on().contains("The Mirror Builds"),
            "asking moved the choice"
        );
        // Return closes that cell by the node, and opens nothing.
        let answered = Instant::now();
        opened.returns(answered);
        assert_eq!(opened.closes(), ["MIRROR"]);
        assert_eq!(opened.asked(), [""; 0], "Return opened the cell too");
        assert_eq!(
            under(&opened),
            "closing The Mirror Builds \u{b7} its row goes once it has ended"
        );
        // Held, it does no more: the row under it isn't opened.
        opened.returns(answered + Duration::from_millis(40));
        assert_eq!(opened.closes(), [""; 0], "a held Return closed again");
        assert_eq!(opened.asked(), [""; 0], "a held Return opened a cell");
        // The node took it, which says nothing more, and the row
        // goes as the node says the cell has ended.
        let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
        let took = Answered::Closed {
            asked: vec![(mirror, Ok(None))],
            unasked: Vec::new(),
        };
        opened.window.hear(Told::Reach(took)).expect("it hears");
        assert_eq!(
            under(&opened),
            "closing The Mirror Builds \u{b7} its row goes once it has ended"
        );
        let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:MIRROR"]})));
        opened.window.hear(gone).expect("it hears");
        let listed = opened.rows()[..23].join("\n");
        assert!(
            !listed.contains("The Mirror Builds"),
            "a cell that ended is still listed: {listed}"
        );
        // And the line, which said it was closing, says it closed.
        assert_eq!(under(&opened), "closed The Mirror Builds");
    }

    /// Has the node say the cell at `address` has gone.
    fn node_lets_go(opened: &mut Opened, address: &str) {
        let gone = json!({"gone": [format!("cell:{address}")]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
    }

    #[test]
    fn the_line_says_cells_closed_once_the_node_holds_none_of_them() {
        let (mut opened, _) = over_three_cells_in(160);
        // A fourth cell, listed under the three by its older turn.
        let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
        node_says(&mut opened, &[keys]);
        opened.type_in("jj2dd");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["ROOMS1 KEYS02"]);
        let closing = "closing 2 cells \u{b7} their rows go once they have ended";
        node_lets_go(&mut opened, "ROOMS1");
        assert_eq!(under(&opened), closing, "one of the two is held still");
        node_lets_go(&mut opened, "KEYS02");
        assert_eq!(under(&opened), "closed 2 cells");
        // Words that took the line since are left as they are.
        opened.type_in("ggdd");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["MIRROR"]);
        opened.type_in("u");
        let nothing = under(&opened);
        node_lets_go(&mut opened, "MIRROR");
        assert_eq!(under(&opened), nothing, "the line's words were taken");
    }

    #[test]
    fn an_ask_about_several_is_let_go_once_other_cells_lie_on_its_rows() {
        let (mut opened, _) = over_three_cells_in(160);
        opened.type_in("2dd");
        // A cell listed under the rows asked over moves none of them,
        // and the ask stands.
        let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
        node_says(&mut opened, &[keys]);
        assert!(
            under(&opened).starts_with("close 2 cells?"),
            "the ask went though its rows hold the same cells: {}",
            under(&opened)
        );
        // That cell comes to need him and is listed among them, no
        // key pressed: the line named neither cell, so it asks no
        // more, and Return closes nothing.
        let keys = turned("KEYS02", "Keys for Rooms", "needs-you", 11);
        node_says(&mut opened, &[keys]);
        assert_eq!(
            under(&opened),
            "the list moved under these rows \u{b7} nothing closed"
        );
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), [""; 0], "cells it never named closed");
    }

    #[test]
    fn escape_or_any_other_key_keeps_the_cell_and_return_is_then_the_list_s() {
        let (mut opened, _) = over_three_cells_in(160);
        opened.asked();
        opened.type_in("dd");
        assert!(
            under(&opened).starts_with("close The Mirror Builds?"),
            "nothing asked: {}",
            under(&opened)
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(at_right(&opened.rows()[23]).find("close"), None);
        assert!(
            opened.rested_on().contains("The Mirror Builds"),
            "Escape did more than keep it"
        );
        // Return after it opens the row, as it does with nothing asked.
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), [""; 0], "a cell kept was closed");
        assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
        // A key that moves the choice keeps the cell too, and Return
        // then is of the row it moved to: the rooms', two down.
        let (mut opened, _) = over_three_cells_in(160);
        opened.type_in("ddj");
        assert_eq!(at_right(&opened.rows()[23]).find("close"), None);
        opened.type_in("j");
        opened.asked();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), [""; 0], "a cell kept was closed");
        assert_eq!(opened.asked(), ["look away", "join ROOMS1"]);
        // A cell kept is no part of what is asked after it: Return
        // then closes the cell that ask names, and it alone.
        let (mut opened, _) = over_three_cells_in(160);
        opened.type_in("dd");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("jdd");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["GATE01"], "a cell kept was closed");
    }

    #[test]
    fn a_count_or_rows_selected_are_asked_about_once_naming_how_many() {
        let (mut opened, top) = over_three_cells_in(160);
        opened.type_in("2dd");
        assert_eq!(
            under(&opened),
            "close 2 cells? \u{b7} their worktrees and folders stay \u{b7} 1 turn is cut short \
             \u{b7} Return closes them \u{b7} Escape keeps them"
        );
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["MIRROR GATE01"]);
        assert_eq!(
            under(&opened),
            "closing 2 cells \u{b7} their rows go once they have ended"
        );
        // V selects rows and one d asks about them, as it takes a
        // selection of his editor's: the selection ends as it asks.
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("jjd");
        assert!(
            under(&opened).starts_with("close 3 cells? \u{b7} their worktrees"),
            "the three selected aren't asked about: {}",
            under(&opened)
        );
        assert_eq!(
            rows_looking(&opened, top, Looks::INVERSE),
            [2],
            "rows are selected still"
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), [""; 0], "cells kept were closed");
    }

    #[test]
    fn return_closes_the_cell_asked_about_whatever_the_list_lays_under_it() {
        let (mut opened, _) = over_three_cells_in(160);
        opened.type_in("dd");
        // The mirror ends by itself while the line asks, so the
        // choice rests on another cell's row: Return is still of the
        // cell the line names, and the node says what became of it.
        let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:MIRROR"]})));
        opened.window.hear(gone).expect("it hears");
        assert!(
            !opened.rested_on().contains("The Mirror Builds"),
            "the mirror is listed still"
        );
        assert!(
            under(&opened).starts_with("close The Mirror Builds?"),
            "the ask went with the row: {}",
            under(&opened)
        );
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["MIRROR"], "another cell was closed");
    }

    #[test]
    fn a_cell_the_node_won_t_close_is_said_in_its_words_and_takes_a_standing_ask() {
        let (mut opened, _) = over_three_cells_in(160);
        opened.type_in("dd");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["MIRROR"]);
        // He asks about another cell before the node has answered.
        opened.type_in("jjdd");
        assert!(
            under(&opened).starts_with("close Rooms Link to Rooms?"),
            "the rooms aren't asked about: {}",
            under(&opened)
        );
        let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
        let refused = Failure::new(Exit::Refused, "the node refused to close MIRROR")
            .because("it answered: only its person closes it");
        let answered = Answered::Closed {
            asked: vec![(mirror, Err(refused))],
            unasked: Vec::new(),
        };
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        assert_eq!(
            under(&opened),
            "can't close The Mirror Builds \u{b7} it answered: only its person closes it"
        );
        // Return under those words answers no ask: the rooms are
        // kept, and their row is opened as Return opens any.
        opened.asked();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), [""; 0], "closed under other words");
        assert_eq!(opened.asked(), ["look away", "join ROOMS1"]);
    }

    #[test]
    fn a_row_that_is_no_cell_has_nothing_to_close_and_u_has_nothing_to_bring_back() {
        let (mut opened, _) = over_three_cells_in(160);
        // A level out the rows are lists, which nothing closes.
        opened.type_in("-dd");
        assert_eq!(under(&opened), "no cell on this row to close");
        opened.type_in("2dd");
        assert_eq!(under(&opened), "no cell among these rows to close");
        // Nothing was closed from this window, which u says in words
        // no close that failed would be read in.
        opened.type_in("u");
        let said = under(&opened);
        assert_eq!(said, "no cell closed here to bring back");
        for failed in ["fail", "can't", "not closed", "nothing"] {
            assert!(!said.contains(failed), "it reads as a failed close: {said}");
        }
        assert_eq!(opened.closes(), [""; 0], "something was closed");
        assert_eq!(opened.reopens(), [""; 0], "something was reopened");
    }

    /// Closes the cells `keys` take in the finder's list, Return
    /// answering, and hears the node say it handed each on, its
    /// session then as `session` says it by its address: null for
    /// one the node said nothing of.
    fn closes_with(opened: &mut Opened, keys: &str, session: impl Fn(&str) -> Value) {
        opened.type_in(keys);
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let cells = opened.closed.try_iter().last().expect("cells are closed");
        let asked = cells.into_iter().map(|cell| {
            let session = Some(session(&cell.address)).filter(|said| !said.is_null());
            (cell, Ok(session))
        });
        let took = Answered::Closed {
            asked: asked.collect(),
            unasked: Vec::new(),
        };
        opened.window.hear(Told::Reach(took)).expect("it hears");
    }

    /// A session here that works in a worktree named for `address`,
    /// under no fence.
    fn works_here(address: &str) -> Value {
        let folder = format!("/home/kestrel/work/trees/{}", address.to_lowercase());
        json!({"here": true, "presence": {"cwd": folder, "fence": "none"}})
    }

    /// That session as its record says it ran under `fence`.
    fn fenced(address: &str, fence: &Value) -> Value {
        let mut session = works_here(address);
        session["presence"]["fence"] = fence.clone();
        session
    }

    #[test]
    fn a_cell_that_ran_under_a_fence_comes_back_under_it_and_one_that_names_none_doesn_t() {
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "dd", |address| {
            fenced(address, &json!("strict"))
        });
        node_lets_go(&mut opened, "MIRROR");
        opened.type_in("u");
        assert_eq!(
            opened.reopens(),
            ["MIRROR /home/kestrel/work/trees/mirror under strict"]
        );
        // A record that says nothing of a fence might be a fenced
        // cell's: it is brought back by nothing here.
        closes_with(&mut opened, "dd", |address| fenced(address, &Value::Null));
        node_lets_go(&mut opened, "GATE01");
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "can't bring Gate on a Room back \u{b7} its record names no fence it can come back \
             under"
        );
        assert_eq!(
            opened.reopens(),
            [""; 0],
            "a cell that names no fence was handed to the shell"
        );
    }

    #[test]
    fn u_brings_back_the_cell_last_closed_once_it_has_ended_and_says_its_row_returns() {
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "dd", works_here);
        // The node holds it still: it hasn't ended, so nothing is
        // handed to the shell, and u asks again once it has.
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "The Mirror Builds hasn't ended yet \u{b7} u brings it back once it has"
        );
        assert_eq!(
            opened.reopens(),
            [""; 0],
            "a cell still running was reopened"
        );
        node_lets_go(&mut opened, "MIRROR");
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
        let bringing = "bringing The Mirror Builds back \u{b7} its row returns once it runs";
        assert_eq!(under(&opened), bringing);
        // The shell took it, which says nothing more.
        let mirror = turned("MIRROR", "The Mirror Builds", "quiet", 11);
        let back = Back {
            id: "MIRROR".to_owned(),
            folder: "/home/kestrel/work/trees/mirror".to_owned(),
            fence: None,
        };
        let cell = Cell {
            address: "MIRROR".to_owned(),
            name: "The Mirror Builds".to_owned(),
            session: "MIRROR".to_owned(),
            standing: Standing::NeedsYou,
            quest: String::new(),
        };
        let took = Answered::Reopened(vec![(cell, back)], Ok(()));
        opened.window.hear(Told::Reach(took)).expect("it hears");
        assert_eq!(under(&opened), bringing);
        // Its row returns as the node holds it again, and the line,
        // which said it was coming, says it is back.
        node_says(&mut opened, &[mirror]);
        let listed = opened.rows()[..23].join("\n");
        assert!(
            listed.contains("The Mirror Builds"),
            "a cell brought back isn't listed: {listed}"
        );
        assert_eq!(under(&opened), "The Mirror Builds is back");
        // It is closed no more, so u has nothing left to bring back.
        opened.type_in("u");
        assert_eq!(under(&opened), "no cell closed here to bring back");
        assert_eq!(opened.reopens(), [""; 0], "a cell was reopened twice");
    }

    #[test]
    fn u_takes_back_one_close_whole_and_u_again_the_close_before_it() {
        let (mut opened, _) = over_three_cells_in(160);
        let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
        node_says(&mut opened, &[keys]);
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, "MIRROR");
        // Two more at one count, one of them in a room.
        let in_a_room = |address: &str| match address {
            "KEYS02" => json!({"here": false, "machine": "kestrel"}),
            here => works_here(here),
        };
        closes_with(&mut opened, "j2dd", in_a_room);
        node_lets_go(&mut opened, "ROOMS1");
        // One of the two hasn't ended: neither is brought back yet.
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "2 cells haven't all ended yet \u{b7} u brings them back once they have"
        );
        assert_eq!(
            opened.reopens(),
            [""; 0],
            "one was reopened without the other"
        );
        node_lets_go(&mut opened, "KEYS02");
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["ROOMS1 /home/kestrel/work/trees/rooms1"]);
        assert_eq!(
            under(&opened),
            "bringing Rooms Link to Rooms back \u{b7} its row returns once it runs \u{b7} 1 can't \
             come back"
        );
        // And u again brings back what the close before it took.
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
        opened.type_in("u");
        assert_eq!(under(&opened), "no cell closed here to bring back");
    }

    #[test]
    fn a_count_before_u_takes_back_that_many_closes_at_once_the_last_of_them_first() {
        let (mut opened, _) = over_three_cells_in(160);
        let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
        node_says(&mut opened, &[keys]);
        for closed in ["MIRROR", "GATE01", "ROOMS1"] {
            closes_with(&mut opened, "dd", works_here);
            node_lets_go(&mut opened, closed);
        }
        // A fourth close, whose cell hasn't ended: a count that
        // reaches it and the close before hands neither over.
        closes_with(&mut opened, "dd", works_here);
        opened.type_in("2u");
        assert_eq!(
            under(&opened),
            "2 cells haven't all ended yet \u{b7} u brings them back once they have"
        );
        assert_eq!(opened.reopens(), [""; 0], "one was reopened early");
        // Each is its own close still, the last of them the last.
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "Keys for Rooms hasn't ended yet \u{b7} u brings it back once it has"
        );
        node_lets_go(&mut opened, "KEYS02");
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["KEYS02 /home/kestrel/work/trees/keys02"]);
        // Two closes at one count, handed over together, the later
        // close's cell first.
        opened.type_in("2u");
        let both = "ROOMS1 /home/kestrel/work/trees/rooms1, GATE01 /home/kestrel/work/trees/gate01";
        assert_eq!(opened.reopens(), [both]);
        assert_eq!(
            under(&opened),
            "bringing 2 cells back \u{b7} their rows return once they run"
        );
        // A count past the closes kept takes back what there is.
        opened.type_in("5u");
        assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
        opened.type_in("2u");
        assert_eq!(under(&opened), "no cell closed here to bring back");
    }

    #[test]
    fn a_dot_asks_again_over_as_many_rows_as_the_last_close_took_and_closes_nothing() {
        let (mut opened, _) = over_three_cells_in(160);
        let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
        let links = turned("LINKS3", "Links Carry It", "quiet", 8);
        let ports = turned("PORTS4", "Ports Open Late", "quiet", 7);
        let doors = turned("DOORS5", "Doors Stay Shut", "quiet", 6);
        node_says(&mut opened, &[keys, links, ports, doors]);
        // With no close yet there is nothing to do again, whatever
        // the count, and an ask Escape kept was no close.
        opened.type_in("2.");
        assert_eq!(under(&opened), "no close here yet to do again");
        opened.type_in("2dd");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(".");
        assert_eq!(under(&opened), "no close here yet to do again");
        // A count of three over the last two rows closes those two,
        // and the count is what a dot asks over again, whole.
        closes_with(&mut opened, "jjjjj3dd", works_here);
        node_lets_go(&mut opened, "PORTS4");
        node_lets_go(&mut opened, "DOORS5");
        // The last close is the window's, as what `u` brings back
        // is: a finder put away and floated again asks as it asked.
        opened.type_in("ZZ");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gg.");
        let asks = |opened: &Opened| {
            let says = under(opened);
            says.split(" \u{b7} ").next().unwrap_or_default().to_owned()
        };
        assert_eq!(asks(&opened), "close 3 cells?");
        assert_eq!(opened.closes(), [""; 0], "asking again closed them");
        // A count before it takes that count's place, and Escape
        // keeps the cells: an ask kept is no close to do again.
        opened.type_in("2.");
        assert_eq!(asks(&opened), "close 2 cells?");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gg.");
        assert_eq!(asks(&opened), "close 3 cells?");
        // It asks from the chosen row, over what rows the list has.
        opened.type_in("jjj.");
        assert_eq!(asks(&opened), "close 2 cells?");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Return on a dot's ask closes what it named, and the count
        // that took its place is what the next dot asks over.
        opened.type_in("gg1.");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["MIRROR"]);
        node_lets_go(&mut opened, "MIRROR");
        opened.type_in(".");
        assert_eq!(asks(&opened), "close Gate on a Room?");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Rows selected are as many as they are.
        closes_with(&mut opened, "ggVjd", works_here);
        node_lets_go(&mut opened, "GATE01");
        node_lets_go(&mut opened, "ROOMS1");
        opened.type_in("gg.");
        assert_eq!(asks(&opened), "close 2 cells?");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(opened.closes(), ["KEYS02 LINKS3"]);
    }

    #[test]
    fn a_cell_nothing_here_reopens_is_said_with_why_and_one_the_shell_refuses_is_kept() {
        let (mut opened, _) = over_three_cells_in(160);
        let in_a_room = |_: &str| json!({"here": false, "machine": "kestrel"});
        closes_with(&mut opened, "dd", in_a_room);
        node_lets_go(&mut opened, "MIRROR");
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "can't bring The Mirror Builds back \u{b7} it ran on kestrel, where nothing reopens \
             one yet"
        );
        assert_eq!(
            opened.reopens(),
            [""; 0],
            "a room's cell was handed to the shell"
        );
        // One the node closed while saying nothing of its session.
        closes_with(&mut opened, "dd", |_| Value::Null);
        node_lets_go(&mut opened, "GATE01");
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "can't bring Gate on a Room back \u{b7} the node never said its session"
        );
        // One the node refused to close was never closed, so u has
        // nothing of it to bring back.
        opened.type_in("dd");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let rooms = opened.closed.try_iter().last().expect("it's closed");
        let refused = Failure::new(Exit::Refused, "the node refused to close ROOMS1");
        let unclosed = Answered::Closed {
            asked: vec![(rooms[0].clone(), Err(refused))],
            unasked: Vec::new(),
        };
        opened.window.hear(Told::Reach(unclosed)).expect("it hears");
        opened.type_in("u");
        assert_eq!(under(&opened), "no cell closed here to bring back");
        // The shell refuses one: said in its words, and u asks again.
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, "ROOMS1");
        opened.type_in("u");
        let handed = opened.reopened.try_iter().last().expect("it's handed over");
        let refusal = Failure::new(Exit::Refused, "the shell didn't reopen it")
            .because("it said: refused: no session with an id and a folder");
        let refused = Answered::Reopened(handed, Err(refusal));
        opened.window.hear(Told::Reach(refused)).expect("it hears");
        let said = "can't bring Rooms Link to Rooms back \u{b7} it said: refused: no session with \
            an id and a folder";
        assert_eq!(under(&opened), said);
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["ROOMS1 /home/kestrel/work/trees/rooms1"]);
        // A shell that says no reason is said by what it didn't do.
        let handed = vec![(rooms[0].clone(), handed_back())];
        let bare = Failure::new(Exit::Unavailable, "the shell may not have reopened it");
        let silent = Answered::Reopened(handed, Err(bare));
        opened.window.hear(Told::Reach(silent)).expect("it hears");
        assert_eq!(
            under(&opened),
            "can't bring Rooms Link to Rooms back \u{b7} the shell may not have reopened it"
        );
        // A shell too slow to answer that opened it all the same: the
        // node holds it again by then, so nothing more is said of it
        // and it is closed no more.
        opened.type_in("u");
        let runs = turned("ROOMS1", "Rooms Link to Rooms", "quiet", 10);
        node_says(&mut opened, &[runs]);
        let handed = vec![(rooms[0].clone(), handed_back())];
        let late = Failure::new(Exit::Unavailable, "the shell may not have reopened it");
        let slow = Answered::Reopened(handed, Err(late));
        opened.window.hear(Told::Reach(slow)).expect("it hears");
        assert_eq!(under(&opened), "Rooms Link to Rooms is back");
        opened.type_in("u");
        assert_eq!(under(&opened), "no cell closed here to bring back");
    }

    #[test]
    fn cells_brought_back_together_are_back_once_each_runs_and_why_not_is_the_first_s() {
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "2dd", works_here);
        node_lets_go(&mut opened, "MIRROR");
        node_lets_go(&mut opened, "GATE01");
        opened.type_in("u");
        let bringing = "bringing 2 cells back \u{b7} their rows return once they run";
        assert_eq!(under(&opened), bringing);
        // One of the two runs again: the line waits for the other.
        let mirror = turned("MIRROR", "The Mirror Builds", "quiet", 11);
        node_says(&mut opened, &[mirror]);
        assert_eq!(under(&opened), bringing);
        let gate = turned("GATE01", "Gate on a Room", "quiet", 12);
        node_says(&mut opened, &[gate]);
        assert_eq!(under(&opened), "2 cells are back");
        // Neither of two can come back, each for a reason of its own:
        // the line names the first and says why of it.
        let (mut opened, _) = over_three_cells_in(160);
        let neither = |address: &str| match address {
            "MIRROR" => json!({"here": false, "machine": "kestrel"}),
            _ => Value::Null,
        };
        closes_with(&mut opened, "2dd", neither);
        node_lets_go(&mut opened, "MIRROR");
        node_lets_go(&mut opened, "GATE01");
        opened.type_in("u");
        assert_eq!(
            under(&opened),
            "can't bring 2 cells back \u{b7} The Mirror Builds \u{b7} it ran on kestrel, where \
             nothing reopens one yet"
        );
    }

    #[test]
    fn a_close_is_taken_back_from_another_list_and_from_a_finder_floated_again() {
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, "MIRROR");
        // A level out, where the rows are lists, u takes it back.
        opened.type_in("-u");
        assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
        // A finder put away and floated again holds what was closed
        // from the one before it: the closes are the window's.
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, "MIRROR");
        opened.type_in("ZZ");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
    }

    /// What brings the rooms' session back.
    fn handed_back() -> Back {
        Back {
            id: "ROOMS1".to_owned(),
            folder: "/home/kestrel/work/trees/rooms1".to_owned(),
            fence: None,
        }
    }

    #[test]
    fn a_cell_that_came_back_another_way_is_closed_no_more_and_other_words_are_left() {
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, "MIRROR");
        // His launcher reopened it: the node holds it again.
        let mirror = turned("MIRROR", "The Mirror Builds", "quiet", 11);
        node_says(&mut opened, std::slice::from_ref(&mirror));
        opened.type_in("u");
        assert_eq!(under(&opened), "no cell closed here to bring back");
        assert_eq!(opened.reopens(), [""; 0], "a cell that runs was reopened");
        // Words that took the line while a cell was coming back are
        // left as they are once it is back.
        let (mut opened, _) = over_three_cells_in(160);
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, "MIRROR");
        opened.type_in("u");
        assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
        opened.type_in("-dd");
        node_says(&mut opened, &[mirror]);
        assert_eq!(under(&opened), "no cell on this row to close");
    }

    #[test]
    fn rows_selected_stay_the_rows_he_chose_as_the_node_lays_the_list_again() {
        let (mut opened, top) = over_three_cells();
        opened.type_in("j");
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("j");
        assert_eq!(rows_looking(&opened, top, Looks::INVERSE), [1, 2]);
        // A cell that comes to need him is listed above them, with no
        // key of his, and the rows he chose are the ones still lit.
        let keys = turned("KEYS02", "Keys for Rooms", "needs-you", 11);
        node_says(&mut opened, &[keys]);
        let listed = opened.rows().join("\n");
        assert!(listed.contains("Keys for Rooms"), "no fourth: {listed}");
        assert_eq!(rows_looking(&opened, top, Looks::INVERSE), [2, 3]);
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
        // And y copies those two, not the rows now where they stood.
        let before = opened.window.aside.len();
        opened.type_in("y");
        let wrote = handed_since(&opened, before);
        assert!(wrote.contains(LAST_TWO), "not the rows chosen: {wrote:?}");
        assert!(opened.rested_on().contains("Gate on a Room"), "it moved");
    }

    #[test]
    fn g_v_selects_again_the_rows_last_selected_from_where_they_began_to_where_they_ended() {
        let (mut opened, top) = over_three_cells_in(160);
        let lit = |opened: &Opened| rows_looking(opened, top, Looks::INVERSE);
        // With no rows selected yet in this finder the line says so,
        // and the keys are the list's still, with none selected.
        opened.type_in("gv");
        assert_eq!(under(&opened), "no rows selected here yet");
        assert_eq!(lit(&opened), [0]);
        // Rows selected from the gate's down to the rooms' and let go.
        opened.type_in("j");
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("j");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gg");
        assert_eq!(lit(&opened), [0]);
        // g v selects them again, the choice on the row it ended on.
        opened.type_in("gv");
        assert_eq!(lit(&opened), [1, 2]);
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
        assert!(opened.rested_on().contains("Rooms Link"), "not its end");
        // y copies them and leaves the choice on the first, and g v
        // then ends where the selection did all the same.
        opened.type_in("y");
        assert_eq!(sides(&opened.rows()[23]).0, "NOR", "y left rows selected");
        assert!(
            opened.rested_on().contains("Gate on a Room"),
            "not the first"
        );
        opened.type_in("gv");
        assert_eq!(lit(&opened), [1, 2]);
        assert!(opened.rested_on().contains("Rooms Link"), "not its end");
        // The choice moved takes the selection's end with it, above
        // the row it began on too, and that is then the last.
        opened.type_in("kk");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("Ggv");
        assert_eq!(lit(&opened), [0, 1]);
        assert!(
            opened.rested_on().contains("The Mirror Builds"),
            "not its end"
        );
        opened.type_in("jj");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // A cell that comes to need him is listed above the gate's
        // row and the rooms', and g v selects from the row he began
        // on to the one he ended on, not the rows where those stood.
        let keys = turned("KEYS02", "Keys for Rooms", "needs-you", 11);
        node_says(&mut opened, &[keys]);
        opened.type_in("gggv");
        assert_eq!(lit(&opened), [2, 3]);
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
        assert!(opened.rested_on().contains("Rooms Link"), "not the row");
        // Over rows selected the pair is no key, and they stay.
        opened.type_in("gv");
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
        assert_eq!(under(&opened), "g v not here", "the row under the line");
        assert_eq!(lit(&opened), [2, 3]);
        // The list of the portal's keys is another list, and so is a
        // finder floated again: neither has rows selected before.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(":help");
        opened.returns(Instant::now());
        opened.type_in("gv");
        assert_eq!(under(&opened), "no rows selected here yet");
        opened.type_in("Vj");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("ZZ");
        opened.finds();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gv");
        assert_eq!(under(&opened), "no rows selected here yet");
    }

    #[test]
    fn rows_of_the_finder_s_list_are_copied_as_they_read_and_lit_a_moment() {
        let (mut opened, top) = over_three_cells();
        let first = opened.rested_on();
        let looking = |opened: &Opened, look: Looks| rows_looking(opened, top, look);
        // y y hands his clipboard the chosen row as it reads, its
        // name and the address it ends in, with a line's end.
        let before = opened.window.aside.len();
        opened.type_in("y");
        let copied = Instant::now();
        opened.pressed_at(KeyCode::Char('y'), copied);
        // "The Mirror Builds  MIRROR\n", as the clipboard is handed it.
        let mirror = "\u{1b}]52;c;VGhlIE1pcnJvciBCdWlsZHMgIE1JUlJPUgo=\u{1b}\\";
        let wrote = handed_since(&opened, before);
        assert!(wrote.contains(mirror), "not the mirror's row: {wrote:?}");
        let line = opened.rows().swap_remove(23);
        assert_eq!(line.find("yanked"), None, "a copy of one row is said");
        // It's lit for the language's moment, dimmed where no theme
        // colours the chosen row, and no longer.
        assert_eq!(looking(&opened, Looks::DIM), [0]);
        let until = copied + language::yank_flash();
        assert_eq!(opened.window.modes.wakes(), Some(until));
        opened.window.hear(Told::Woke(until)).expect("it hears");
        assert_eq!(
            looking(&opened, Looks::DIM),
            [0u16; 0],
            "lit past its moment"
        );
        // V selects from the chosen row, the keys that move the choice
        // taking its end on, and the line says how much as it says of
        // lines selected on a cell.
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "1 line"));
        opened.type_in("jj");
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "3 lines"));
        assert_eq!(looking(&opened, Looks::INVERSE), [0, 1, 2]);
        // y copies them, each with its end, says how many past two as
        // his editor does, and leaves the choice on the first of them.
        let before = opened.window.aside.len();
        opened.type_in("y");
        let all = "\u{1b}]52;c;VGhlIE1pcnJvciBCdWlsZHMgIE1JUlJPUgpHYXRlIG9uIGEgUm9vbSAgR0FURTAx\
            ClJvb21zIExpbmsgdG8gUm9vbXMgIFJPT01TMQo=\u{1b}\\";
        let wrote = handed_since(&opened, before);
        assert!(wrote.contains(all), "not the three rows: {wrote:?}");
        let line = opened.rows().swap_remove(23);
        assert_eq!(
            (at_left(&line), under(&opened).as_str()),
            ("NOR", "3 lines yanked")
        );
        assert_eq!(opened.rested_on(), first, "the choice isn't on the first");
        assert_eq!(looking(&opened, Looks::DIM), [0, 1, 2]);
        // A key puts the light out, and a selection Escape ends
        // leaves the chosen row alone lit and copies nothing.
        opened.type_in("j");
        assert_eq!(looking(&opened, Looks::DIM), [0u16; 0], "lit past a key");
        // It begins where the choice is, wherever that is by then.
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("j");
        assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
        assert_eq!(looking(&opened, Looks::INVERSE), [1, 2]);
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(looking(&opened, Looks::INVERSE), [2]);
        assert_eq!(at_left(&opened.rows()[23]), "NOR", "selecting still");
    }

    #[test]
    fn a_count_of_rows_past_the_list_s_end_copies_those_it_has_and_no_row_copies_none() {
        let (mut opened, top) = over_three_cells();
        // A count past the list's end copies as many rows as it has,
        // and two are too few to say how many, as in his editor.
        opened.type_in("j");
        let before = opened.window.aside.len();
        opened.type_in("9yy");
        let rest = LAST_TWO;
        let wrote = handed_since(&opened, before);
        assert!(wrote.contains(rest), "not the last two rows: {wrote:?}");
        assert_eq!(rows_looking(&opened, top, Looks::DIM), [1, 2]);
        let line = opened.rows().swap_remove(23);
        assert_eq!(line.find("yanked"), None, "a copy of two rows is said");
        assert!(opened.rested_on().contains("Gate on a Room"), "it moved");
        // A selection taken upward holds the rows one taken down
        // would, and leaves the choice on the first of them.
        opened.type_in("j");
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        opened.type_in("k");
        assert_eq!(rows_looking(&opened, top, Looks::INVERSE), [1, 2]);
        let before = opened.window.aside.len();
        opened.type_in("y");
        let wrote = handed_since(&opened, before);
        assert!(wrote.contains(rest), "not the same two rows: {wrote:?}");
        assert!(
            opened.rested_on().contains("Gate on a Room"),
            "not on its first"
        );
        // A list with no row has none to copy, and says so.
        opened.type_in("izzzz");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let before = opened.window.aside.len();
        opened.type_in("yy");
        let nothing = handed_since(&opened, before);
        assert!(!nothing.contains("\u{1b}]52;"), "copied: {nothing:?}");
        assert_eq!(under(&opened), "no row to yank");
    }

    /// A window on the gate that has just come to show the rooms, by
    /// `:e`, with when it heard them joined.
    fn come_to_the_rooms(size: (u16, u16)) -> (Opened, Instant) {
        let mut opened = opened_in("echo ready; sleep 30", size);
        opened.until("ready");
        node_says(&mut opened, &all_turned(10));
        assert_eq!(
            opened.window.wakes(),
            None,
            "a name stands with no cell come to"
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        runs(&mut opened, "e ROOMS1");
        assert_eq!(opened.asked(), ["join ROOMS1"]);
        let heard = Instant::now();
        opened.hears_joined("ROOMS1", "echo at ROOMS1; sleep 30");
        (opened, heard)
    }

    /// The rows of the window drawn as the name over a cell is, where
    /// no theme colours it: with the square's own colours swapped.
    fn rows_named(opened: &Opened) -> Vec<u16> {
        let frame = opened.window.frame();
        let swapped = |row: u16| frame.get(0, row).style.looks.has(Looks::INVERSE);
        (0..frame.rows).filter(|row| swapped(*row)).collect()
    }

    #[test]
    fn another_cell_s_name_stands_large_over_its_screen_a_moment_whatever_is_typed() {
        let (mut opened, heard) = come_to_the_rooms((60, 15));
        // Thirteen rows are the cell's: a band of four in their
        // middle, the name's letters set apart in it and centred, and
        // the address beneath, which a name alone doesn't tell him.
        let named = "R o o m s   L i n k   t o   R o o m s";
        let rows = opened.rows();
        assert_eq!(rows[5], format!("{}{named}", " ".repeat(11)));
        assert_eq!(rows[6], format!("{}ROOMS1", " ".repeat(27)));
        assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
        let frame = opened.window.frame();
        let bold = |column, row| frame.get(column, row).style.looks.has(Looks::BOLD);
        assert!(bold(11, 5), "the name isn't bold");
        assert!(!bold(27, 6), "the address is as large as the name");
        // It stands a moment from when the cell was shown.
        let until = opened.window.wakes().expect("it's to be woken");
        let moment = Duration::from_millis(1500);
        assert!(until >= heard + moment, "it comes down too soon");
        assert!(until <= Instant::now() + moment, "it stands too long");
        // What else the window is to be woken for comes when it's due,
        // whichever of the two is the sooner.
        opened.type_in(" ");
        let verbs = opened.window.modes.wakes().expect("the leader waits");
        opened.window.names_the_cell(verbs);
        assert_eq!(opened.window.wakes(), Some(verbs), "the name is waited for");
        let before = verbs.checked_sub(moment * 2).expect("a time");
        opened.window.names_the_cell(before);
        let sooner = Some(before + moment);
        assert_eq!(opened.window.wakes(), sooner, "the verbs are waited for");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.window.named = Some(until);
        // No key puts it out, the keys he types then being the ones
        // it's there for, nor does a time short of its own.
        opened.type_in("j");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        let short = until.checked_sub(Duration::from_millis(1)).expect("a time");
        opened.window.hear(Told::Woke(short)).expect("it hears");
        assert_eq!(
            opened.rows()[5].trim(),
            named,
            "a key or a wake took it down"
        );
        // Its time takes it down, and the window asks to be woken no more.
        opened.window.hear(Told::Woke(until)).expect("it hears");
        assert_eq!(rows_named(&opened), [0u16; 0], "it stands past its moment");
        assert_eq!(opened.window.wakes(), None);
        // The moment is a second and a half, from when it's named.
        let at = Instant::now();
        opened.window.names_the_cell(at);
        assert_eq!(opened.window.wakes(), Some(at + moment));
        opened.until("at ROOMS1");
    }

    #[test]
    fn a_window_told_nothing_more_takes_the_name_down_itself_once_its_moment_is_over() {
        let (mut opened, heard) = come_to_the_rooms((60, 15));
        let mut frames = Frames::first(&mut opened.window).expect("it draws");
        let started = Timed::start();
        while !rows_named(&opened).is_empty() {
            assert!(
                started.within(PATIENCE),
                "the name stood until something else was heard: it {}",
                started.said(PATIENCE)
            );
            assert_eq!(turns(&mut frames, &mut opened), None);
        }
        assert!(frames.owed, "it came down in no frame the window owes");
        let stood = heard.elapsed();
        assert!(stood >= Duration::from_millis(1500), "it stood {stood:?}");
    }

    #[test]
    fn a_window_he_comes_back_to_names_its_cell_again_for_its_moment() {
        let (mut opened, _) = come_to_the_rooms((60, 15));
        let until = opened.window.wakes().expect("it's to be woken");
        opened.window.hear(Told::Woke(until)).expect("it hears");
        assert_eq!(rows_named(&opened), [0u16; 0], "it stands past its moment");
        // Leaving the window names nothing: he isn't there to read it.
        let left = Told::Terminal(Event::FocusLost, Instant::now());
        opened.window.hear(left).expect("it hears");
        assert_eq!(rows_named(&opened), [0u16; 0], "it's named as he leaves");
        let counted = opened.window.counts_on();
        assert_eq!(counted, None, "a window left counts on a name");
        // Coming back names the cell as coming to it did, from when
        // the window heard he was back and for the same moment.
        let back = Instant::now();
        let came = Told::Terminal(Event::FocusGained, back);
        opened.window.hear(came).expect("it hears");
        let named = "R o o m s   L i n k   t o   R o o m s";
        assert_eq!(opened.rows()[5].trim(), named);
        assert_eq!(opened.rows()[6].trim(), "ROOMS1");
        assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
        let over = back + Duration::from_millis(1500);
        assert_eq!(opened.window.wakes(), Some(over));
        opened.window.hear(Told::Woke(over)).expect("it hears");
        assert_eq!(rows_named(&opened), [0u16; 0], "it stands past its moment");
        // Under the finder it isn't drawn, as no name is, and stands
        // where the finder is put away within its moment.
        opened.finds();
        let again = Told::Terminal(Event::FocusGained, Instant::now());
        opened.window.hear(again).expect("it hears");
        assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the finder");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("ZZ");
        assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
    }

    #[test]
    fn a_window_names_the_cell_it_opens_on_and_no_cell_under_its_finder() {
        let mut opened = opened_in("echo ready; sleep 30", (60, 15));
        // Held with nobody to tell it anything, it draws and is done.
        let (_, nobody) = mpsc::channel();
        let ended = Frames::held(&mut opened.window, &nobody, &mut String::new());
        assert_eq!(ended.expect("it draws"), Ended::Left);
        let rows = opened.rows();
        assert_eq!(rows[5].trim(), "G a t e   o n   a   R o o m");
        assert_eq!(rows[6].trim(), "GATE01");
        assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
        // The finder's list names each cell, and the keys are its own.
        opened.finds();
        assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the finder");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the list");
        opened.type_in(":");
        let under = rows_named(&opened);
        assert_eq!(
            under, [0u16; 0],
            "it shows beside a list a command line is over"
        );
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Put away within the name's moment, it leaves the name standing.
        opened.type_in("ZZ");
        assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
        // The leader's verbs float over the same rows once they're named.
        opened.type_in(" ");
        assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
        let verbs = opened.window.modes.wakes().expect("the leader waits");
        opened.window.hear(Told::Woke(verbs)).expect("it hears");
        assert!(opened.window.modes.lists(), "the verbs aren't named");
        assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the verbs");
    }

    #[test]
    fn a_name_too_long_to_set_apart_is_said_plain_and_a_short_window_says_what_fits() {
        // Twenty-six squares hold the name whole, not set apart.
        let (mut opened, _) = come_to_the_rooms((30, 15));
        assert_eq!(
            opened.rows()[5],
            format!("{}Rooms Link to Rooms", " ".repeat(5))
        );
        let mut sized = |columns: u16, rows: u16| {
            let resized = Told::Terminal(Event::Resize(columns, rows), Instant::now());
            opened.window.hear(resized).expect("it hears");
            (opened.rows(), rows_named(&opened))
        };
        // Set apart it is thirty-seven squares, which takes forty-one
        // with the two left clear at each side.
        let (rows, _) = sized(41, 15);
        assert_eq!(rows[5], "  R o o m s   L i n k   t o   R o o m s");
        let (rows, _) = sized(40, 15);
        assert_eq!(rows[5].trim(), "Rooms Link to Rooms");
        // Fewer than it takes whole hold it cut, as a name is cut anywhere.
        let (rows, named) = sized(20, 15);
        let cut = terminal_kit::layout::cut("Rooms Link to Rooms", 16);
        assert_eq!(rows[5].trim(), cut, "it isn't cut to the window less four");
        assert!(cut.ends_with('\u{2026}'), "sixteen squares held it whole");
        assert_eq!(named, [4, 5, 6, 7]);
        // A screen of fewer than four rows has the name on its first
        // and the address beneath, and a screen of one row the name.
        let (rows, named) = sized(30, 5);
        assert_eq!(
            rows[..2],
            ["     Rooms Link to Rooms", "            ROOMS1"]
        );
        assert_eq!(named, [0, 1, 2]);
        let (rows, named) = sized(30, 3);
        assert_eq!(rows[0], "     Rooms Link to Rooms");
        assert_eq!(named, [0]);
        // A window with no row over the line's two is the cell's own,
        // with none for a name.
        let (rows, named) = sized(30, 2);
        assert_eq!((rows.len(), named), (2, vec![]), "a row was found for it");
    }

    #[test]
    fn the_name_over_a_cell_is_drawn_in_the_theme_s_accent_where_it_has_one() {
        let (mut opened, _) = come_to_the_rooms((60, 15));
        let (accent, on_accent) = (Color::Rgb { r: 1, g: 2, b: 3 }, Color::Black);
        opened.window.theme = Theme::of(&[("accent", accent), ("on_accent", on_accent)], &[]);
        let frame = opened.window.frame();
        for (column, row) in [(0, 4), (11, 5), (27, 6), (59, 7)] {
            let style = frame.get(column, row).style;
            assert_eq!(
                (style.ink, style.ground),
                (on_accent, accent),
                "{column} {row}"
            );
        }
        let beside = frame.get(0, 3).style;
        assert_eq!(beside.ground, Color::Reset, "the band is a row too tall");
    }

    #[test]
    fn a_selection_the_cell_draws_over_ends_and_the_line_says_why() {
        let script = "printf 'one two\\nthree'; read -r go; printf '\\033[2J\\033[Hnew'; sleep 30";
        let mut opened = opened(script);
        opened.until("three");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
        assert_eq!(sides(&opened.rows()[7]), ("V-L", "1 line"));
        opened.window.joined.write(b"\n".to_vec());
        // The screen shows what the cell drew a moment before the
        // window hears that it did, so the line's word is waited for.
        opened.until("changed under");
        // He's still shown the lines he was selecting on, which the
        // cell's clearing put above what it shows now.
        assert_eq!(opened.rows()[..2], ["one two", "three"]);
        let line = opened.rows().swap_remove(7);
        assert_eq!(
            at_left(&line),
            "NOR 2 lines back",
            "it's named selecting still"
        );
        let changed = "the screen changed under what was selected";
        assert_eq!(under(&opened), changed);
        assert_eq!(lit(&opened), vec![]);
        // A window made narrower takes one too, with the same word.
        opened.type_in("k0v");
        assert_eq!(lit(&opened), [(0, 0)]);
        let narrower = Event::Resize(50, 9);
        opened
            .window
            .hear(Told::Terminal(narrower, Instant::now()))
            .expect("it hears");
        assert!(in_normal(&opened), "it's named selecting still");
        assert_eq!(under(&opened), changed);
        assert!(!opened.window.joined.selects(), "the screen holds it still");
    }

    #[test]
    fn a_panic_on_the_window_s_own_thread_is_said_and_doesn_t_end_the_process() {
        // What a panic says to this process's other tests is put back
        // once this one has looked, since the window's own is left set
        // by a thread that panicked.
        let before = panic::take_hook();
        // What stands in for the hook that says a panic notes that it
        // was asked to, so the window's is seen to hand it on.
        let spoken = Arc::new(AtomicBool::new(false));
        let speaks = Arc::clone(&spoken);
        panic::set_hook(Box::new(move |_| speaks.store(true, Ordering::SeqCst)));
        let (tell, told) = mpsc::channel();
        let broke = panic::catch_unwind(|| {
            let _hooked = Hooked::set(tell);
            panic!("the window's thread broke, as this test means it to");
        });
        let said = told.try_recv();
        panic::set_hook(before);
        assert!(
            broke.is_err(),
            "the panic never reached the one waiting on the window"
        );
        assert!(
            spoken.load(Ordering::SeqCst),
            "what broke was never said: the hook before the window's wasn't asked"
        );
        assert!(
            matches!(said, Ok(Told::Broke)),
            "the window wasn't told a thread broke"
        );
    }

    #[test]
    fn a_line_wrapped_past_three_rows_is_read_in_parts_and_a_wide_letter_once() {
        // Two hundred letters fill three of the window's rows of sixty
        // and twenty squares of a fourth; the letters after them are
        // each two squares wide.
        let long = "z".repeat(200);
        let script = format!("echo {long}; echo '\u{65e5}\u{672c}\u{8a9e} ok'; sleep 30");
        let mut opened = opened(&script);
        opened.until("ok");
        assert_eq!(
            opened.window.last_said(),
            format!(
                "{}; {}; \u{65e5}\u{672c}\u{8a9e} ok",
                &long[..180],
                &long[180..]
            ),
            "a line had no end, or a wide letter was read twice"
        );
    }

    #[test]
    fn a_join_s_last_words_are_its_newest_three_lines_with_a_wrapped_one_whole() {
        // Thirty lines, then one that fills the window's sixty columns
        // to the last and ends there, one too long for them that wraps
        // at a space, and one more.
        let full = "x".repeat(60);
        let long = format!("{} stopped answering", "y".repeat(59));
        let script = format!(
            "i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
             echo {full}; echo '{long}'; echo last; sleep 30"
        );
        let mut opened = opened(&script);
        opened.until("last");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
        opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
        assert_eq!(
            opened.window.frame().row_text(0),
            "line 1",
            "the window isn't scrolled back"
        );
        assert_eq!(
            opened.window.last_said(),
            format!("{full}; {long}; last"),
            "not the newest three lines, each whole and none run into the next"
        );
    }

    #[test]
    fn a_cell_s_title_reaches_the_window_s_terminal() {
        let mut opened = opened("printf '\\033]0;its title\\007'; sleep 30");
        // With no mark for the portal in the theme, the words alone,
        // and no space before them.
        opened.until_written("\u{1b}]0;its title\u{7}");
    }

    #[test]
    fn a_title_opens_with_the_theme_s_mark_for_the_portal_and_a_space() {
        // A mark of the test's own, so none is spelt here that the
        // theme might change: the house.
        let script =
            "printf '\\033]0;its title\\007'; read -r go; printf '\\033]0;\\007'; sleep 30";
        let mut opened = opened(script);
        opened.window.theme = Theme::of(&[], &[("portal", "\u{2302}")]);
        // Before the cell's program says a title through the join, the
        // one the node holds for it, pi's letter and its folder kept.
        opened.window.title_by_the_cell().expect("it's written");
        opened.until_written("\u{1b}]0;\u{2302} π - Gate on a Room - core.nix\u{7}");
        opened.until_written("\u{1b}]0;\u{2302} its title\u{7}");
        // A title of no words is the mark alone, with no space after.
        opened.gives();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until_written("\u{1b}]0;\u{2302}\u{7}");
        // A cell the node holds no title for is titled by its name.
        opened.window.held.took(&json!({"records": [
            {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
                "title": "", "id": "s1", "standing": "moving"},
        ]}));
        opened.window.title_by_the_cell().expect("it's written");
        opened.until_written("\u{1b}]0;\u{2302} Gate on a Room\u{7}");
    }

    #[test]
    fn a_held_title_put_back_can_t_end_the_title_early() {
        // The cell keeps the title it found, sets its own, and puts
        // back what it found, which was none: the title the node holds
        // for the cell stands in.
        let script = "read -r go; printf '\\033[22;0t\\033]0;its own\\007\\033[23;0t'; \
            printf '\\033]0;done\\007'; sleep 30";
        let mut opened = opened(script);
        let more = "π - Gate\u{7}\u{1b}]52;c;bm8=\u{7} on a Room - core.nix";
        opened.window.held.took(&json!({"records": [
            {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
                "title": more, "id": "s1", "standing": "moving"},
        ]}));
        opened.gives();
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        // The whole sequence, so neither the cell's name in its place
        // nor an escape let through with the bell dropped would pass.
        opened.until_written("\u{1b}]0;π - Gate]52;c;bm8= on a Room - core.nix\u{7}");
        opened.until_written("done");
    }

    #[test]
    fn a_mark_the_theme_s_file_spells_with_more_in_it_can_t_end_the_title_early() {
        let mut opened = opened("sleep 30");
        let more = "\u{2302}\u{7}\u{1b}]52;c;bm8=\u{7}";
        opened.window.theme = Theme::of(&[], &[("portal", more)]);
        opened.window.title_by_the_cell().expect("it's written");
        opened.until_written("\u{1b}]0;\u{2302}]52;c;bm8= π - Gate on a Room - core.nix\u{7}");
    }

    #[test]
    fn what_a_cell_copies_reaches_the_clipboard_and_nothing_is_read_out_of_it() {
        // It copies "hello", asks what the clipboard holds, and says
        // whatever it was answered.
        let script = "printf '\\033]52;c;aGVsbG8=\\007\\033]52;c;?\\007'; \
            read -r -t 1 answer; printf 'heard[%s]' \"$answer\"; sleep 30";
        let mut opened = opened(script);
        let written = opened.until_written("aGVsbG8=");
        assert!(
            written.contains("52;c;aGVsbG8="),
            "what it copied didn't go to the clipboard: {written:?}"
        );
        let (rows, _) = opened.until("heard[");
        assert_eq!(rows[0], "heard[]", "the clipboard was read out to the cell");
    }

    #[test]
    fn each_note_its_line_shows_him_is_in_the_journal_once_its_frame_is_drawn() {
        let (heard, journal, folder) = journal::tests::listening("window");
        let mut opened = among_turns();
        opened.window.journal = journal;
        opened.window.journal.opened(&opened.window.cell);
        let began = journal::tests::next(&heard).expect("the opening");
        assert!(
            began.starts_with("MESSAGE=opened on GATE01 (Gate on a Room)\n"),
            "the window's opening was said as {began:?}"
        );
        // A frame that says nothing new of the line tells the journal
        // nothing.
        opened.window.draw().expect("it draws");
        assert_eq!(journal::tests::next(&heard), None, "a frame with no note");
        // A command that is none says so on the line, and those words
        // are the journal's once the frame that shows them is drawn,
        // however many frames show them after.
        runs(&mut opened, "nonesuch");
        let unknown = "E492: Not an editor command: nonesuch";
        notes(&opened, &[unknown]);
        assert_eq!(
            journal::tests::next(&heard),
            None,
            "said before it was shown"
        );
        opened.window.draw().expect("it draws");
        opened.window.draw().expect("it draws");
        let said = journal::tests::next(&heard).expect("the note");
        assert!(
            said.ends_with(&format!("\nPORTAL_SAID={unknown}\n")),
            "the line's note was said as {said:?}"
        );
        assert_eq!(journal::tests::next(&heard), None, "a note said twice");
        journal::tests::gone(&folder);
    }

    #[test]
    fn a_line_he_ran_is_at_up_in_the_realm_s_next_window_and_its_file_failing_is_journalled() {
        let (opens, state) = keeping("history", "echo ready; sleep 30", Came::Named);
        let mut opened = window_on(opens, (60, 14));
        runs(&mut opened, "nonesuch");
        opened.type_in("/ready");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        drop(opened);
        let next = Opens {
            last: state.last("home"),
            ..opens_on("echo ready; sleep 30", Came::Named)
        };
        let mut opened = window_on(next, (60, 14));
        opened.type_in(":");
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        let ran = Mode::Command("nonesuch".to_owned());
        assert_eq!(opened.window.modes.mode, ran, "the last window's line");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // What it sought is at Up on the search line, and no line.
        opened.type_in("?");
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        let (typed, back) = ("ready".to_owned(), true);
        let sought = Mode::Search { typed, back };
        assert_eq!(opened.window.modes.mode, sought, "what it sought");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The file gone, and a link in its place into a folder that
        // isn't there: the next line he runs can't be written, which
        // no line tells him and the journal is told once.
        let (heard, journal, folder) = journal::tests::listening("history");
        opened.window.journal = journal;
        let file = state.0.join("portal/history/home");
        std::fs::remove_file(&file).expect("the file kept");
        std::os::unix::fs::symlink(state.0.join("no folder/home"), &file).expect("a link");
        let mut said = Vec::new();
        for line in ["nonesuch", "nor this"] {
            runs(&mut opened, line);
            opened.window.draw().expect("it draws");
            said.extend(std::iter::from_fn(|| journal::tests::next(&heard)));
        }
        let of_the_file = |entry: &&String| entry.contains("the command line's history at ");
        let failed: Vec<_> = said.iter().filter(of_the_file).collect();
        let [failed] = failed.as_slice() else {
            panic!("the file's failing wasn't said once: {said:?}");
        };
        assert!(
            failed.contains("/portal/history/home wasn't written: "),
            "{failed:?} doesn't say what failed"
        );
        assert!(
            failed.ends_with("\nPRIORITY=3\nSYSLOG_IDENTIFIER=portal\n"),
            "{failed:?} isn't weighed as a failure"
        );
        journal::tests::gone(&folder);
    }

    /// A folder of programs in `state` whose `portal` is a link to
    /// the first of two builds, and what has it name the second,
    /// as an update does.
    fn two_builds(state: &State) -> (PathBuf, impl Fn()) {
        let (bin, store) = (state.0.join("bin"), state.0.join("store"));
        std::fs::create_dir_all(&bin).expect("a folder of programs");
        for build in ["one", "two"] {
            std::fs::create_dir_all(store.join(build)).expect("a build's folder");
            std::fs::write(store.join(build).join("portal"), build).expect("a program");
        }
        let link = bin.join("portal");
        std::os::unix::fs::symlink(store.join("one/portal"), &link).expect("its link");
        let updates = move || {
            std::fs::remove_file(&link).expect("the link is taken");
            std::os::unix::fs::symlink(store.join("two/portal"), &link).expect("its link");
        };
        (bin, updates)
    }

    #[test]
    fn a_newer_portal_installed_is_said_at_the_line_s_right_and_to_the_journal() {
        let state = State::of("window-newer");
        let (bin, updates) = two_builds(&state);
        let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
        opened.until("the gate");
        let (heard, journal, folder) = journal::tests::listening("newer");
        opened.window.journal = journal;
        opened.window.newer = Newer::among(Some(bin.into_os_string()));
        let bottom = |opened: &Opened| opened.rows()[13].clone();
        assert!(
            !bottom(&opened).contains("newer"),
            "said of its own program"
        );
        // An update has `portal` name another file, and the next
        // thing the window hears has it read so.
        updates();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let said = bottom(&opened);
        assert!(said.ends_with("  newer portal: :restart"), "{said:?}");
        let entries: Vec<_> = std::iter::from_fn(|| journal::tests::next(&heard)).collect();
        let of_it = |entry: &&String| entry.starts_with("MESSAGE=a newer portal is installed: ");
        let [entry] = entries.iter().filter(of_it).collect::<Vec<_>>()[..] else {
            panic!("it wasn't journalled once: {entries:?}");
        };
        assert!(
            entry.contains("/store/two/portal\n"),
            "{entry:?} names no file"
        );
        // It stands at his next key, and is journalled no more.
        opened.type_in("jk");
        let stood = bottom(&opened).ends_with("newer portal: :restart");
        assert!(stood, "it went");
        let again = std::iter::from_fn(|| journal::tests::next(&heard)).any(|entry| of_it(&&entry));
        assert!(!again, "journalled a second time");
        journal::tests::gone(&folder);
    }

    /// Hears the terminal lose the focus at `at`.
    fn left_at(opened: &mut Opened, at: Instant) {
        let left = Told::Terminal(Event::FocusLost, at);
        let ended = opened.window.hear(left).expect("it hears");
        assert_eq!(ended, None, "losing the focus ended the window");
    }

    /// Wakes the window at `at`, and gives how that ended it.
    fn woken_at(opened: &mut Opened, at: Instant) -> Option<Ended> {
        opened.window.hear(Told::Woke(at)).expect("it hears")
    }

    /// Holds the window to staying a minute after `at`, away since
    /// `lost`, and moves `at` there.
    fn stays(opened: &mut Opened, lost: Instant, at: &mut Instant, by: &str) {
        left_at(opened, lost);
        *at += Duration::from_secs(60);
        assert_eq!(woken_at(opened, *at), None, "it began again {by}");
    }

    #[test]
    fn a_newer_portal_takes_this_one_s_place_once_he_is_away_with_nothing_to_miss() {
        let state = State::of("window-renewed");
        let (bin, updates) = two_builds(&state);
        let mut opened = opened_in("seq 1 40; echo the gate; sleep 30", (100, 15));
        opened.until("the gate");
        opened.window.named = None;
        let lost = Instant::now();
        let mut at = lost + focus::AWAY;
        // With the portal it opened with installed, it stays.
        left_at(&mut opened, lost);
        assert_eq!(opened.window.wakes(), Some(at), "no look");
        assert_eq!(woken_at(&mut opened, at), None, "with none newer");
        opened.window.newer = Newer::among(Some(bin.into_os_string()));
        updates();
        // Each thing of his it holds keeps it.
        opened.type_in("5");
        stays(&mut opened, lost, &mut at, "with a count typed");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("g");
        stays(&mut opened, lost, &mut at, "with a pair's first key typed");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("\"+");
        stays(&mut opened, lost, &mut at, "with a register named");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in("gg");
        stays(&mut opened, lost, &mut at, "back up the cell's lines");
        opened.type_in("G:res");
        stays(&mut opened, lost, &mut at, "with a command half typed");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // The way out of a cell half pressed is a key that waits.
        opened.gives();
        opened.press(KeyCode::Char('\\'), KeyModifiers::CONTROL);
        stays(&mut opened, lost, &mut at, "with the way out half pressed");
        opened.press(KeyCode::Char('n'), KeyModifiers::CONTROL);
        assert!(!opened.window.types_to_the_cell(), "the keys stayed its");
        opened.window.opening = Some("ROOMS1".to_owned());
        stays(&mut opened, lost, &mut at, "with a cell asked for");
        opened.window.opening = None;
        opened.window.buffers.wants("GATE01", "GATE01");
        stays(&mut opened, lost, &mut at, "with a buffer wanted");
        opened.window.buffers.unwants();
        opened.window.named = Some(at + focus::AWAY);
        stays(&mut opened, lost, &mut at, "with the cell's name standing");
        opened.window.named = None;
        // A key of his says he is there, whatever the terminal said.
        left_at(&mut opened, lost);
        opened.press(KeyCode::Char('l'), KeyModifiers::NONE);
        assert_eq!(opened.window.wakes(), None, "looked for at his key");
        at += Duration::from_secs(60);
        assert_eq!(woken_at(&mut opened, at), None, "it began again at his key");
        // Away, and nothing held: the newer one takes its place.
        left_at(&mut opened, at);
        let early = at + focus::AWAY.saturating_sub(Duration::from_secs(1));
        assert_eq!(woken_at(&mut opened, early), None, "before he was away");
        let renewed = woken_at(&mut opened, at + focus::AWAY);
        let standing = Ended::Renewed { typing: false };
        assert_eq!(renewed, Some(standing), "it stayed, or gave the keys");
    }

    #[test]
    fn a_window_left_typing_to_its_cell_goes_too_and_says_the_keys_were_the_cell_s() {
        let state = State::of("window-renewed-typing");
        let (bin, updates) = two_builds(&state);
        let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
        opened.until("the gate");
        opened.window.named = None;
        opened.window.newer = Newer::among(Some(bin.into_os_string()));
        updates();
        opened.gives();
        opened.type_in("half a thought");
        let lost = Instant::now();
        left_at(&mut opened, lost);
        let early = lost + focus::AWAY.saturating_sub(Duration::from_secs(1));
        assert_eq!(woken_at(&mut opened, early), None, "before he was away");
        let renewed = woken_at(&mut opened, lost + focus::AWAY);
        let typing = Ended::Renewed { typing: true };
        assert_eq!(renewed, Some(typing), "it stayed, or took the keys");
    }

    #[test]
    fn a_window_he_reads_a_record_in_stays_though_a_newer_portal_is_installed() {
        let state = State::of("window-renewed-record");
        let (bin, updates) = two_builds(&state);
        let mut opened = recorded_by("echo the gate; sleep 30", "echo all said in $1; sleep 30");
        records(&mut opened);
        opened.window.named = None;
        opened.window.newer = Newer::among(Some(bin.into_os_string()));
        updates();
        let lost = Instant::now();
        let mut at = lost + focus::AWAY;
        assert!(opened.window.reads_a_record(), "no record is read");
        stays(&mut opened, lost, &mut at, "over a record");
        // The record closed, the same look finds nothing held.
        runs(&mut opened, "q");
        back_at_the_gate(&mut opened, ":q");
        opened.window.named = None;
        left_at(&mut opened, lost);
        let renewed = woken_at(&mut opened, at + Duration::from_secs(60));
        let standing = Ended::Renewed { typing: false };
        assert_eq!(renewed, Some(standing), "it stayed at the cell");
    }

    #[test]
    fn a_window_that_took_another_s_place_says_so_and_is_without_the_focus() {
        let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
        opened.until("the gate");
        let began = Instant::now();
        let (heard, journal, folder) = journal::tests::listening("began-again");
        opened.window.journal = journal;
        opened
            .window
            .began_again(began, Some("0a1b2c3d".to_owned()), false);
        notes(
            &opened,
            &[
                "the portal began again on a newer build",
                "0a1b2c3d",
                "marks, registers and jumps are new",
            ],
        );
        assert_eq!(opened.window.wakes(), Some(began + focus::AWAY), "its look");
        assert!(!opened.window.focus.has, "it took the focus");
        assert!(!opened.window.types_to_the_cell(), "it gave the keys");
        assert_eq!(journal::tests::next(&heard), None, "keys not given, said");
        // One that took the place of a window left typing has the
        // keys the cell's as that one had, and says the same.
        opened.window.began_again(began, None, true);
        assert!(opened.window.types_to_the_cell(), "the keys weren't given");
        let unnamed = opened.window.modes.note.as_ref().map(Vec::len);
        assert_eq!(unnamed, Some(2), "a build made up, or nothing said");
        assert!(!opened.window.focus.has, "it took the focus with the keys");
        let said = journal::tests::next(&heard).unwrap_or_default();
        let whose = " he types to the cell, by the portal before it\n";
        assert!(said.contains(whose), "the journal heard {said:?}");
        journal::tests::gone(&folder);
        // His next key is the cell's: nothing is taken as a command.
        opened.type_in(":q");
        assert!(opened.window.types_to_the_cell(), "a key was the window's");
    }

    #[test]
    fn only_an_end_that_starts_another_portal_says_so_and_whether_of_itself() {
        let began = |ended: Ended| ended.starts_another();
        assert_eq!(began(Ended::Again), Some(Began::Asked), "at his word");
        let standing = Ended::Renewed { typing: false };
        assert_eq!(began(standing), Some(Began::Standing), "of itself");
        let typing = Ended::Renewed { typing: true };
        assert_eq!(began(typing), Some(Began::Typing), "of itself, typing");
        for stays in [Ended::Left, Ended::Stopped, Ended::Lost] {
            assert_eq!(stays.starts_another(), None, "{stays:?} started one");
        }
    }

    #[test]
    fn a_window_s_end_is_weighed_for_the_journal_by_whether_he_asked_for_it() {
        let went = |code, said: &str| {
            Ok(Ended::Went {
                code,
                said: said.to_owned(),
            })
        };
        let ends: [(io::Result<Ended>, Weight, &str); 10] = [
            (Ok(Ended::Left), Weight::Said, "he closed it"),
            (Ok(Ended::Again), Weight::Said, "he started it again"),
            (
                Ok(Ended::Renewed { typing: true }),
                Weight::Said,
                "it started again by itself, a newer one installed and he away",
            ),
            (Ok(Ended::Stopped), Weight::Said, "a signal stopped it"),
            (
                Ok(Ended::Lost),
                Weight::Failed,
                "its terminal could no longer be read",
            ),
            (
                Ok(Ended::Broke),
                Weight::Failed,
                "one of the portal's own threads broke",
            ),
            (
                went(Some(0), "bye"),
                Weight::Said,
                "its join ended with 0, last saying: bye",
            ),
            (
                went(Some(7), "no session answers"),
                Weight::Odd,
                "its join ended with 7, last saying: no session answers",
            ),
            (
                went(None, ""),
                Weight::Odd,
                "its join ended by a signal, last saying: ",
            ),
            (
                Err(io::Error::other("no terminal")),
                Weight::Failed,
                "it couldn't be held: no terminal",
            ),
        ];
        for (ended, weight, how) in ends {
            assert_eq!(
                journalled(&ended),
                (weight, how.to_owned()),
                "for {ended:?}"
            );
        }
    }

    /// A window on the gate, the keys its own, whose records are
    /// written by a shell's script in the place of the program that
    /// reads a log: the session's id is the script's first word.
    fn recorded_by(cell: &str, record: &str) -> Opened {
        let mut opened = opened_in(cell, (60, 15));
        opened.until("the gate");
        opened.window.recorded.program = ["sh", "-c", record, "sh"].map(str::to_owned).to_vec();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened
    }

    /// Runs `:Record` and hears the record until it's shown.
    fn records(opened: &mut Opened) {
        runs(opened, "Record");
        let (rows, ended) = opened.until("all said in s1");
        assert_eq!(ended, None, "the record ended the window");
        let gate = rows.iter().any(|row| row.contains("the gate"));
        assert!(!gate, "the cell is shown with its record: {rows:?}");
    }

    /// Holds the window to the gate's own screen with no record over
    /// it, as it's heard next.
    fn back_at_the_gate(opened: &mut Opened, by: &str) {
        let (rows, ended) = opened.until("the gate");
        assert_eq!(ended, None, "{by} ended the window");
        let record = rows.iter().any(|row| row.contains("all said in"));
        assert!(!record, "{by} left the record shown: {rows:?}");
        assert_eq!(opened.window.record_says(), None, "{by} kept a record");
    }

    #[test]
    fn record_shows_the_session_s_record_in_its_cell_s_place_and_goes_back_to_the_cell() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        records(&mut opened);
        said_in_normal(&opened, ":q goes back");
        // The keys that move over a cell's screen and search it do
        // so over the record, and the line goes on saying what it
        // is once the note of its opening is gone.
        opened.type_in("/said in");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert!(opened.window.joined.found().is_some(), "nothing found");
        opened.type_in("gg");
        assert_eq!(opened.window.modes.note, None, "a note is said still");
        let rows = opened.rows();
        let said = rows[14] == "record of Gate on a Room \u{b7} :q goes back";
        assert!(names_normal(&rows[13]) && said, "{:?}", &rows[13..]);
        // What closes the window closes the record, as it closes a
        // finder, and the cell is there as it was left. Its name
        // isn't said over it: he went to no other cell, and the
        // moment it stood as the window opened is over.
        opened.window.named = None;
        opened.type_in(":q");
        let closed = opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(closed, None, ":q over a record closed the window");
        back_at_the_gate(&mut opened, ":q");
        assert_eq!(opened.window.named, None, "its own record named it");
        shows_in_normal(&opened, "GATE01");
        // So does what goes to the cell before this one, which asks
        // the node for no other cell.
        records(&mut opened);
        opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
        back_at_the_gate(&mut opened, "Ctrl+^");
        assert_eq!(opened.asked(), [""; 0], "another cell was asked for");
        // Keys given back are the cell's, which is shown to take them.
        records(&mut opened);
        opened.type_in("i");
        assert_eq!(opened.window.modes.mode, Mode::Cell);
        back_at_the_gate(&mut opened, "i");
        // With no record over it, what closes the window closes it.
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened.type_in(":q");
        let closed = opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(closed, Some(Ended::Left));
        // And what starts the portal again ends it as asked to be.
        opened.type_in(":rest");
        let again = opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            again,
            Some(Ended::Again),
            ":rest didn't end it to start again"
        );
    }

    #[test]
    fn a_record_that_can_t_be_shown_says_why_over_its_cell() {
        let notes = |opened: &Opened| opened.window.modes.note.clone().unwrap_or_default();
        // The program that reads a record ends so where the session
        // has no log on this machine and it was named no node to
        // ask (`Exit::NotFound`), having written why: what a node
        // refused in it keeps on its page, and doesn't end.
        let refused = "that session runs on kestrel, and no link carries a session's entries yet";
        let record = format!("echo \"{refused}\"; exit 66");
        let mut opened = recorded_by("echo the gate; sleep 30", &record);
        runs(&mut opened, "Record");
        opened.until("isn't on this machine");
        let elsewhere = "Gate on a Room's record isn't on this machine";
        assert_eq!(notes(&opened), [elsewhere, refused], "the node's words");
        back_at_the_gate(&mut opened, "a record elsewhere");
        // One that ended so and wrote nothing has no why to say.
        opened.window.recorded.program = ["sh", "-c", "exit 66", "sh"].map(str::to_owned).to_vec();
        runs(&mut opened, "Record");
        opened.until("isn't on this machine");
        assert_eq!(notes(&opened), [elsewhere], "an end with nothing said");
        back_at_the_gate(&mut opened, "a record nobody gave");
        // Any other end is said by the last words it left.
        let broke = "echo its log is cut short; exit 1";
        opened.window.recorded.program = ["sh", "-c", broke, "sh"].map(str::to_owned).to_vec();
        runs(&mut opened, "Record");
        opened.until("ended");
        let ended = "the record of Gate on a Room ended";
        assert_eq!(notes(&opened), [ended, "its log is cut short"]);
        back_at_the_gate(&mut opened, "a record that broke");
        // A program that can't be run is said too, and the cell stays.
        opened.window.recorded.program = vec!["/nowhere/portal-record".to_owned()];
        runs(&mut opened, "Record");
        let unread = "couldn't read the record of Gate on a Room";
        assert_eq!(notes(&opened).first().map(String::as_str), Some(unread));
        back_at_the_gate(&mut opened, "a record that never ran");
        // A cell the node names no session for has nothing to read.
        opened.window.cell.session.clear();
        runs(&mut opened, "Record");
        assert_eq!(notes(&opened), ["Gate on a Room has no session to read"]);
    }

    #[test]
    fn a_cell_under_its_record_is_heard_still_and_its_end_is_the_window_s() {
        // Once it's told to go on the cell asks its terminal where
        // its cursor is, says what it was answered and ends, all of
        // which the window hears only after the record is over it.
        let cell = "echo the gate; read -r go; printf '\\033[6n'; read -r -d R at; \
            echo \"gate went on at ${at#*[}\"; exit 3";
        let mut opened = recorded_by(cell, "echo all said in $1; sleep 30");
        opened.window.joined.write(b"\n".to_vec());
        runs(&mut opened, "Record");
        assert!(opened.window.record_says().is_some(), "no record shown");
        let (_, ended) = opened.until("what no screen says");
        let Some(Ended::Went { code, said }) = ended else {
            panic!("the cell's end didn't end the window: {ended:?}");
        };
        assert_eq!(code, Some(3), "the code the cell ended with");
        // The answer is where the cell's own cursor was, on the
        // cell's own screen, and no place on the record's.
        assert!(said.ends_with("gate went on at 3;1"), "its last: {said:?}");
        assert_eq!(opened.window.record_says(), None, "the record stayed");
    }

    #[test]
    fn what_a_record_let_go_held_is_handed_back_once_it_has_had_time_to_end() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        let hears = |opened: &mut Opened| {
            let silent = Told::Node(Heard::Silent);
            opened.window.hear(silent).expect("it hears");
        };
        let owes = |opened: &Opened| opened.window.recorded.owed.is_some();
        hears(&mut opened);
        assert!(!owes(&opened), "owed with no record shown");
        records(&mut opened);
        assert!(!owes(&opened), "owed while one is shown");
        // Let go, its program is hung up on and its screen freed as
        // that ends: what's heard before then hands nothing back.
        runs(&mut opened, "q");
        back_at_the_gate(&mut opened, ":q");
        hears(&mut opened);
        assert!(owes(&opened), "handed back before it ended");
        opened.window.recorded.ends = Duration::ZERO;
        hears(&mut opened);
        assert!(!owes(&opened), "never handed back");
        // A record another cell took the place of is let go too.
        opened.window.recorded.ends = Duration::from_secs(60);
        records(&mut opened);
        runs(&mut opened, "e MIRROR");
        asked_for_and_shown(&mut opened, "MIRROR");
        assert!(owes(&opened), "one left under another cell");
    }

    #[test]
    fn a_record_read_leaves_its_cell_unsaid_as_looked_at_and_what_is_sent_the_cell_s() {
        let cell = "echo the gate; read -r go; echo gate heard $go; sleep 30";
        let (opens, state) = showing("shows-record", cell, Came::Named);
        let mut opened = window_on(opens, (60, 15));
        opened.until("the gate");
        let record = "echo all said in $1; sleep 30";
        opened.window.recorded.program = ["sh", "-c", record, "sh"].map(str::to_owned).to_vec();
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let said = |name: &str| shown_under(&state, name);
        assert_eq!(said("kitty-4242").as_deref(), Some("GATE01"));
        // The record is what he looks at, so a cell that comes to
        // want him under it rings as one he can't see.
        records(&mut opened);
        assert_eq!(said("kitty-4242"), None, "said under its record");
        assert_eq!(said("GATE01"), None, "said under its record");
        // What is sent while he reads is the cell's, which hears it
        // though its screen isn't the one shown.
        let rest = opened
            .window
            .recording(vec![Does::Send(b"this\n".to_vec())]);
        assert_eq!(rest, [], "the record was sent it");
        // Keys given back show the cell, said looked at from that
        // key, with what it was sent heard meanwhile.
        opened.type_in("i");
        assert_eq!(said("kitty-4242").as_deref(), Some("GATE01"));
        assert_eq!(said("GATE01").as_deref(), Some("GATE01"));
        opened.until("gate heard this");
        assert_eq!(opened.window.record_says(), None, "the record stayed");
    }

    #[test]
    fn a_cell_under_a_record_is_counted_among_those_that_need_him() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        let mut gate = says("GATE01", "Gate on a Room", "needs-you");
        gate["id"] = json!("s1");
        let needs = Told::Node(Heard::Answer(json!({"changed": [gate]})));
        opened.window.hear(needs).expect("it hears");
        // The bar counts every cell that needs him, the shown one
        // among them, and the same over its record and back from it.
        let counts = |opened: &Opened| at_right(&opened.rows()[13]).to_owned();
        assert_eq!(counts(&opened), "W 2");
        records(&mut opened);
        assert_eq!(counts(&opened), "W 2");
        runs(&mut opened, "q");
        back_at_the_gate(&mut opened, ":q");
        assert_eq!(counts(&opened), "W 2");
    }

    #[test]
    fn over_a_record_the_parts_listed_and_gone_between_are_the_things_he_typed() {
        // A record's page draws what he typed on his theme's sunken
        // ground and nothing else on it: two things typed here,
        // each with an answer under it.
        let record = "printf 'all said in %s\\n\\n\\033[48;5;8m Run it \\033[K\\033[m\\n' \"$1\"; \
                      printf 'It ran.\\n\\n\\033[48;5;8m Thanks \\033[K\\033[m\\nWelcome.\\n'; \
                      sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        let mixed = |r, g, b| Color::Rgb { r, g, b };
        let roles = [
            ("sunken", Color::AnsiValue(8)),
            ("muted", mixed(0xb7, 0xb6, 0x9d)),
            ("background", mixed(0x11, 0x1c, 0x18)),
        ];
        opened.window.theme = Theme::of(&roles, &[]);
        records(&mut opened);
        opened.until("Welcome.");
        let stands = |opened: &Opened| {
            let caret = opened.window.frame().caret.expect("a caret");
            (caret.column, caret.row)
        };
        // By its rows' grounds the screen would part at each answer
        // too, and the second key would stop on the first of them.
        opened.type_in("gg");
        opened.type_in("]]");
        assert_eq!(stands(&opened), (1, 2), "the first thing he typed");
        opened.type_in("]]");
        assert_eq!(stands(&opened), (1, 5), "the next, past the answer");
        opened.type_in("[[");
        assert_eq!(stands(&opened), (1, 2), "back to the one before");
        opened.type_in("[[");
        assert_eq!(stands(&opened), (0, 0), "back to what is over the first");
        opened.type_in("]]");
        opened.type_in("gO");
        let (titled, chosen) = outlined(&opened);
        // What stands over the first thing he typed, and the two.
        assert!(titled.ends_with("  3 of 3"), "three parts: {titled}");
        assert_eq!(chosen, "Run it", "the choice is on the one he stands at");
    }

    /// What the line says of the record shown while it says nothing
    /// else, its parts as one.
    fn record_said(opened: &Opened) -> String {
        let says = opened.window.record_says().unwrap_or_default();
        says.join(" \u{b7} ")
    }

    #[test]
    fn record_with_a_number_shows_that_buffer_s_record_over_the_cell_shown() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        // The gate is the first buffer and the mirror the second;
        // the gate is shown again, by a cell that says what it's sent.
        runs(&mut opened, "e MIRROR");
        asked_for_and_shown(&mut opened, "MIRROR");
        runs(&mut opened, "b 1");
        let gate = "echo at GATE01; read -r go; echo gate heard $go; sleep 30";
        opened.hears_joined("GATE01", gate);
        opened.until("at GATE01");
        // No buffer has the number: said as `:b` says it.
        runs(&mut opened, "Record 9");
        notes(&opened, &["E86: Buffer 9 does not exist"]);
        assert_eq!(opened.window.record_says(), None, "a record of none");
        // The mirror's record stands over the gate, which stays the
        // cell shown, and the line says whose it is.
        runs(&mut opened, "Record 2");
        let (rows, ended) = opened.until("all said in s2");
        assert_eq!(ended, None, "the record ended the window");
        let gate = rows.iter().any(|row| row.contains("at GATE01"));
        assert!(!gate, "the cell is shown with the record: {rows:?}");
        assert_eq!(opened.window.cell.address, "GATE01", "the cell under");
        // The row under the bar says whose record it is: the
        // session he reads, not the cell under it. The bar names
        // neither.
        let record = "record of Gate on a Room \u{b7} :q goes back";
        let mirrors = "record of The Mirror Builds \u{b7} :q goes back";
        assert_eq!(record_said(&opened), mirrors);
        // His Escape is for what he reads, and the cell under isn't
        // it: nothing is sent, and the line says so and why. Then
        // it says what the record is again.
        let whose = "the record is another session's";
        opened.press(KeyCode::Esc, KeyModifiers::SHIFT);
        notes(&opened, &["nothing cancelled", whose]);
        // Anything else sent there goes nowhere too, and is said
        // as what it is: only an Escape would have cancelled, however
        // the terminal spells one.
        for (sent, said) in [
            (&b"this\n"[..], "nothing sent"),
            (b"\x1b[27u", "nothing cancelled"),
            (b"\x1b[27;1:3u", "nothing cancelled"),
            (b"\x1b[27~", "nothing sent"),
            (b"\x1b[270u", "nothing sent"),
            (b"\x1b", "nothing cancelled"),
        ] {
            let rest = opened.window.recording(vec![Does::Send(sent.to_vec())]);
            assert_eq!(rest, [], "what was sent went on");
            notes(&opened, &[said, whose]);
        }
        opened.type_in("j");
        assert_eq!(under(&opened), mirrors, "what the line says after");
        // The number of the cell shown, or none, is that cell's own
        // record, which takes the other's place; what's sent over it
        // is the cell's, which heard nothing sent over the mirror's.
        for own in ["Record 1", "Record"] {
            runs(&mut opened, "Record 2");
            opened.until("all said in s2");
            runs(&mut opened, own);
            opened.until("all said in s1");
            assert_eq!(record_said(&opened), record, ":{own}");
        }
        let rest = opened
            .window
            .recording(vec![Does::Send(b"that\n".to_vec())]);
        assert_eq!(rest, [], "what was sent went on");
        opened.type_in("i");
        opened.until("gate heard that");
        assert_eq!(opened.window.record_says(), None, "the record stayed");
    }

    #[test]
    fn record_with_a_number_reads_a_buffer_whose_cell_is_gone_and_names_it_as_it_ends() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        buffered(&mut opened, &["MIRROR"]);
        // The node lets the mirror's cell go: its buffer has none
        // to show, and keeps what it was called and its session.
        let gone = Heard::Answer(json!({"gone": ["cell:MIRROR"]}));
        opened.window.hear(Told::Node(gone)).expect("it hears");
        runs(&mut opened, "b 2");
        let none = opened.window.modes.note.clone().unwrap_or_default();
        assert_eq!(
            none.first().map(String::as_str),
            Some("no cell: The Mirror Builds")
        );
        runs(&mut opened, "Record 2");
        opened.until("all said in s2");
        let mirrors = "record of The Mirror Builds \u{b7} :q goes back";
        assert_eq!(record_said(&opened), mirrors);
        // Another session is what he read, so the cell he is back
        // in is named over its screen.
        opened.window.named = None;
        runs(&mut opened, "q");
        opened.until("at GATE01");
        assert_eq!(opened.window.record_says(), None, ":q kept the record");
        assert!(opened.window.named.is_some(), "the cell wasn't named");
        // A record nobody gave is said by the name of the session
        // asked for, never the cell's under it.
        let refused = "that session runs on kestrel, and no link carries a session's entries yet";
        let nowhere = format!("echo \"{refused}\"; exit 66");
        opened.window.recorded.program = ["sh", "-c", &nowhere, "sh"].map(str::to_owned).to_vec();
        runs(&mut opened, "Record 2");
        opened.until("isn't on this machine");
        let elsewhere = "The Mirror Builds's record isn't on this machine";
        notes(&opened, &[elsewhere, refused]);
        // A buffer that kept no session has nothing to read.
        opened.window.buffers = Buffers::kept(None);
        opened.window.buffers.opened("GATE01");
        opened.window.buffers.opened("NOWHERE");
        runs(&mut opened, "Record 2");
        notes(&opened, &["NOWHERE has no session to read"]);
    }

    #[test]
    fn messages_reads_back_what_the_line_told_him_and_goes_back_to_the_cell() {
        // The page's program is a shell's script here. It says how
        // many words are in the file it was named after the word
        // for notes, each ended by a NUL, and of each three the
        // cell and what was said, and removes the file as the
        // program does.
        let page = "echo $1 of $(tr '\\0' '\\n' < \"$2\" | wc -l); tr '\\0' '\\n' < \"$2\" | \
            while read -r at && read -r cell && read -r said; do echo \"$cell: $said\"; done; \
            rm \"$2\"; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", page);
        for wrong in ["nonsense", "messages!", "messages now"] {
            runs(&mut opened, wrong);
            opened.window.draw().expect("it draws");
        }
        runs(&mut opened, "messages");
        opened.until("--notes of 9");
        // The page is whole once its last note is on it: the script
        // says how many it was given before it says the first.
        let (rows, ended) = opened.until("Gate on a Room: E474: Invalid argument");
        assert_eq!(ended, None, "the page ended the window");
        let unknown = "E492: Not an editor command: nonsense";
        for said in [unknown, "E477: No ! allowed", "E474: Invalid argument"] {
            let told = format!("Gate on a Room: {said}");
            assert!(rows.iter().any(|row| row.contains(&told)), "{rows:?}");
        }
        assert_eq!(record_said(&opened), "messages \u{b7} :q goes back");
        said_in_normal(&opened, ":q goes back");
        opened.window.draw().expect("it draws");
        // Nothing typed over the page goes to the cell under it,
        // and the line says so: an Escape would cancel what pi does
        // in a cell he isn't reading.
        let rest = opened.window.recording(vec![Does::Send(vec![0x1b])]);
        assert_eq!(rest, [], "the cell was sent it");
        let unsent = ["nothing cancelled", "these are the portal's messages"];
        assert_eq!(
            opened.window.modes.note.as_deref(),
            Some(&unsent.map(str::to_owned)[..])
        );
        opened.window.draw().expect("it draws");
        // Asked again it reads them anew: the note said since is
        // one more, and what the row said of the page itself was
        // never one.
        runs(&mut opened, "mes");
        opened.until("--notes of 12");
        opened.until("Gate on a Room: nothing cancelled");
        // What closes the window closes the page, and the cell is
        // there unnamed: he went to no other.
        opened.window.named = None;
        runs(&mut opened, "q");
        let (rows, ended) = opened.until("the gate");
        assert_eq!(ended, None, ":q over the messages closed the window");
        assert!(!rows.iter().any(|row| row.contains("--notes")), "{rows:?}");
        assert_eq!(opened.window.record_says(), None, ":q kept the page");
        assert_eq!(opened.window.named, None, "its messages named the cell");
        // Told to forget them it shows nothing, and they are gone.
        runs(&mut opened, "messages clear");
        assert_eq!(opened.window.record_says(), None, "clear showed a page");
        runs(&mut opened, "messages");
        opened.until("--notes of 0");
    }

    #[test]
    fn messages_over_a_record_takes_its_place_and_a_page_that_can_t_be_shown_says_why() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        records(&mut opened);
        runs(&mut opened, "messages");
        opened.until("all said in --notes");
        assert_eq!(record_said(&opened), "messages \u{b7} :q goes back");
        // This page's program read no file, so the notes it was
        // handed are there still.
        let unread = opened.window.recorded.told.handed.clone();
        let unread = unread.expect("the notes were handed over in a file");
        assert!(unread.exists(), "the page was named no file");
        runs(&mut opened, "q");
        back_at_the_gate(&mut opened, ":q");
        opened.window.recorded.program = vec!["/nowhere/portal-record".to_owned()];
        runs(&mut opened, "messages");
        // Neither that file nor the one no program was started on
        // is left.
        assert!(!unread.exists(), "a file no page read was left");
        let left = &opened.window.recorded.told.handed;
        assert_eq!(left, &None, "a file no program reads was left");
        let note = opened.window.modes.note.clone().unwrap_or_default();
        assert_eq!(
            note.first().map(String::as_str),
            Some("couldn't show the messages")
        );
        assert_eq!(opened.window.record_says(), None, "a page of nothing");
    }

    #[test]
    fn a_note_he_types_past_in_a_cell_leaves_the_line_and_is_kept_to_read_back() {
        let mut opened = recorded_by("echo the gate; sleep 30", "true");
        // The keys are the cell's as the line says something that
        // takes none of them, as work that came back late does.
        opened.type_in("i");
        let late = "The Mirror Builds ended";
        opened.window.modes.note = Some(vec![late.to_owned()]);
        opened.window.draw().expect("it draws");
        // A letter typed at once leaves it, unread as it must be,
        // and one typed three seconds on takes it.
        opened.type_in("x");
        let stands = opened.window.modes.note.as_deref();
        assert_eq!(stands, Some(&[late.to_owned()][..]), "gone unread");
        opened.window.draw().expect("it draws");
        let read = Instant::now() + Duration::from_secs(3);
        opened.pressed_at(KeyCode::Char('y'), read);
        assert_eq!(opened.window.modes.note, None, "it stood past his key");
        assert_eq!(opened.window.modes.mode, Mode::Cell, "the key was taken");
        let kept: Vec<String> = opened.window.recorded.told.words().collect();
        assert!(kept.iter().any(|said| said == late), "lost: {kept:?}");
    }

    #[test]
    fn another_cell_opened_over_a_record_takes_its_place() {
        let record = "echo all said in $1; sleep 30";
        let mut opened = recorded_by("echo the gate; sleep 30", record);
        records(&mut opened);
        runs(&mut opened, "e MIRROR");
        asked_for_and_shown(&mut opened, "MIRROR");
        assert_eq!(opened.window.record_says(), None, "the record stayed");
        // The gate's join was left with its record, and what either
        // says of its end is nothing to the window now.
        for left in [0, u64::MAX] {
            let heard = opened.window.hear(Told::Cell(left, Said::Exit));
            assert_eq!(heard.expect("it hears"), None, "join {left} ended it");
        }
        // The record he asks for now is of the cell shown now.
        opened.window.recorded.program = ["sh", "-c", "echo all of $1; sleep 30", "sh"]
            .map(str::to_owned)
            .to_vec();
        runs(&mut opened, "Record");
        opened.until("all of s2");
    }

    /// Has the node say the gate's session runs on another machine,
    /// and this window run on a desk whose clipboard it can read.
    fn runs_afar_from_a_desk(opened: &mut Opened) {
        let session = json!({"key": "session:s1", "kind": "session", "here": false,
            "machine": "kes\u{1b}trel\n"});
        let heard = Told::Node(Heard::Answer(json!({"changed": [session]})));
        opened.window.hear(heard).expect("it hears");
        opened.window.clipboard.with = Some("reads-it");
    }

    /// Ctrl+V as the window's terminal says it, pressed, held on
    /// or let go.
    fn ctrl_v(opened: &mut Opened, kind: KeyEventKind) {
        let mut key = KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL);
        key.kind = kind;
        let heard = Told::Terminal(Event::Key(key), Instant::now());
        opened.window.hear(heard).expect("it hears");
    }

    /// What the clipboard's thread says it held for a cell.
    fn held_for(opened: &mut Opened, address: &str, held: Result<clipboard::Held, String>) {
        let address = address.to_owned();
        let read = clipboard::Read { address, held };
        opened.window.hear(Told::Pasted(read)).expect("it hears");
    }

    /// A cell that says the first `count` bytes it is sent, each by
    /// its number: Ctrl+V is 026 and x is 170.
    fn says_its_bytes(count: u8) -> String {
        let says = format!("dd bs=1 count={count} 2>/dev/null | od -An -to1");
        format!("stty raw -echo; echo ready; {says}; sleep 30")
    }

    #[test]
    fn ctrl_v_is_the_cell_s_own_key_but_over_a_cell_afar_where_a_clipboard_is_read() {
        let mut opened = opened(&says_its_bytes(2));
        opened.until("ready");
        opened.gives();
        runs_afar_from_a_desk(&mut opened);
        // Over a cell on another machine it is the window's, pressed
        // once however long it is held, and the clipboard here is
        // asked for by the cell he pressed it over.
        for kind in [
            KeyEventKind::Press,
            KeyEventKind::Repeat,
            KeyEventKind::Release,
        ] {
            ctrl_v(&mut opened, kind);
        }
        let asked: Vec<clipboard::Ask> = opened.copied.try_iter().collect();
        let (with, address, times) = ("reads-it", "GATE01".to_owned(), 1);
        let ask = clipboard::Ask {
            with,
            address,
            times,
        };
        assert_eq!(asked, [ask]);
        assert_eq!(opened.window.modes.note, None, "a key taken said something");
        // Through ssh, or on no desk, there is none to read and the
        // key is the cell's, as it is over a cell on this machine.
        opened.window.clipboard.with = None;
        ctrl_v(&mut opened, KeyEventKind::Press);
        opened.type_in("x");
        let (rows, _) = opened.until("170");
        let heard = rows.iter().any(|row| row.trim() == "026 170");
        assert!(
            heard,
            "the cell heard more than the one it was sent: {rows:?}"
        );
        assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
    }

    #[test]
    fn ctrl_v_over_a_cell_on_this_machine_reads_no_clipboard_and_reaches_the_cell() {
        let mut opened = opened(&says_its_bytes(1));
        opened.until("ready");
        opened.gives();
        // A desk with a clipboard, and a session the node says
        // runs here.
        opened.window.clipboard.with = Some("reads-it");
        let session = json!({"key": "session:s1", "kind": "session", "here": true});
        let heard = Told::Node(Heard::Answer(json!({"changed": [session]})));
        opened.window.hear(heard).expect("it hears");
        ctrl_v(&mut opened, KeyEventKind::Press);
        opened.until("026");
        assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
    }

    #[test]
    fn words_the_clipboard_held_are_pasted_into_the_cell_he_pressed_ctrl_v_over() {
        let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
        opened.until("ready");
        opened.gives();
        runs_afar_from_a_desk(&mut opened);
        ctrl_v(&mut opened, KeyEventKind::Press);
        let words = clipboard::Held::Words("one \u{1b}two\n".to_owned());
        held_for(&mut opened, "GATE01", Ok(words));
        opened.until("got [one two]");
        assert_eq!(
            opened.window.modes.note, None,
            "a paste that went said something"
        );
    }

    #[test]
    fn a_paste_that_puts_nothing_in_the_cell_says_why_under_the_bar() {
        let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
        opened.until("ready");
        opened.gives();
        runs_afar_from_a_desk(&mut opened);
        // A picture that didn't reach the cell's machine says why,
        // in the words of the thread that carried it, and what
        // could be done is a part a row this narrow leaves out.
        let (afar, again) = ("the picture wasn't taken in 33 s", "Ctrl+V sends it again");
        held_for(&mut opened, "GATE01", Err(format!("{afar}; {again}")));
        notes(&opened, &["nothing pasted", afar, again]);
        assert_eq!(
            under(&opened).trim(),
            format!("nothing pasted \u{b7} {afar}"),
            "the row under the bar"
        );
        // Another's words passed on in a why stay whole, whatever
        // they hold: only what follows the last `; ` is parted.
        let (refused, unmended) = (
            "its machine refused it: \"no room; say `df`\"",
            "nothing you do here mends it",
        );
        held_for(&mut opened, "GATE01", Err(format!("{refused}; {unmended}")));
        notes(&opened, &["nothing pasted", refused, unmended]);
        // Nothing copied is said as his editor says it.
        held_for(&mut opened, "GATE01", Ok(clipboard::Held::Nothing));
        notes(&opened, &["E353: Nothing in register +"]);
        // A clipboard that couldn't be read says why.
        let why = "the clipboard hadn't answered in 5 s";
        held_for(&mut opened, "GATE01", Err(why.to_owned()));
        notes(&opened, &["nothing pasted", why]);
        // Words read for a cell he has since left are pasted into no
        // other: the cell shown never hears them.
        let words = || Ok(clipboard::Held::Words("stray\n".to_owned()));
        held_for(&mut opened, "MIRROR", words());
        notes(
            &opened,
            &["nothing pasted", "MIRROR is no longer the cell shown"],
        );
        // A thread that has gone is said, since it reads nothing.
        let (gone, _) = mpsc::channel();
        opened.window.clipboard.asks = gone;
        ctrl_v(&mut opened, KeyEventKind::Press);
        let gone = "the thread that reads the clipboard has gone";
        notes(&opened, &["nothing pasted", gone]);
        // None of it reached the cell, which still waits on a line.
        opened.type_in("kept");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got [kept]");
    }

    #[test]
    fn a_picture_the_clipboard_held_is_sent_to_the_cell_s_machine_and_its_path_pasted() {
        let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
        opened.until("ready");
        opened.gives();
        runs_afar_from_a_desk(&mut opened);
        let (ends, bytes) = ("png", b"\x89PNG\r\n\x1a\n".to_vec());
        let picture = || clipboard::Held::Picture {
            ends,
            bytes: bytes.clone(),
        };
        // It is sent for the session of the cell he pressed over,
        // to the machine the node names on one line, and the row
        // under the bar says it is on its way.
        held_for(&mut opened, "GATE01", Ok(picture()));
        let asked: Vec<crossing::Ask> = opened.sent.try_iter().collect();
        let sent = crossing::Ask {
            address: "GATE01".to_owned(),
            session: "s1".to_owned(),
            machine: "kestrel".to_owned(),
            ends,
            bytes: bytes.clone(),
        };
        assert_eq!(asked, [sent]);
        notes(&opened, &["sending the picture"]);
        assert_eq!(under(&opened).trim(), "sending the picture", "the row");
        // The path it lies at there is typed as pi's paste types
        // one, and the row says no more that it is on its way.
        let lies = "/tmp/pi-pasted/s1/pi-clipboard-0c9d8b2e.png";
        held_for(
            &mut opened,
            "GATE01",
            Ok(clipboard::Held::Words(lies.to_owned())),
        );
        assert_eq!(opened.window.modes.note, None, "it still says it is sent");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until(&format!("got [{lies}]"));
        // A picture for a cell he has since left is sent nowhere.
        held_for(&mut opened, "MIRROR", Ok(picture()));
        notes(
            &opened,
            &["nothing pasted", "MIRROR is no longer the cell shown"],
        );
        // Nor is one where the node no longer says the cell's
        // session runs on another machine, or the thread has gone.
        let session = json!({"key": "session:s1", "kind": "session", "here": true});
        let heard = Told::Node(Heard::Answer(json!({"changed": [session]})));
        opened.window.hear(heard).expect("it hears");
        held_for(&mut opened, "GATE01", Ok(picture()));
        let here = "the node names no other machine this cell runs on";
        notes(&opened, &["nothing pasted", here, "Ctrl+V sends it again"]);
        runs_afar_from_a_desk(&mut opened);
        let (gone, _) = mpsc::channel();
        opened.window.clipboard.sends = gone;
        held_for(&mut opened, "GATE01", Ok(picture()));
        let gone = "the thread that sends a picture has gone";
        notes(&opened, &["nothing pasted", gone, ":restart starts it"]);
        assert_eq!(opened.sent.try_iter().count(), 0, "a picture was sent");
    }

    #[test]
    fn words_read_once_the_cell_s_record_is_what_he_reads_are_pasted_nowhere() {
        let cell = "echo the gate; read -r a; echo got [$a]; sleep 30";
        let mut opened = recorded_by(cell, "echo all said in $1; sleep 30");
        runs_afar_from_a_desk(&mut opened);
        // He pressed Ctrl+V over the cell, took the keys and asked
        // for its record before the clipboard answered: what he
        // can't see isn't typed into.
        records(&mut opened);
        let words = clipboard::Held::Words("stray\n".to_owned());
        held_for(&mut opened, "GATE01", Ok(words));
        notes(
            &opened,
            &["nothing pasted", "GATE01 is no longer the cell shown"],
        );
        runs(&mut opened, "q");
        back_at_the_gate(&mut opened, ":q");
        opened.gives();
        opened.type_in("kept");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got [kept]");
    }

    /// How often each read asked of the clipboard since the last
    /// look wants its words, each asked for the gate by the desk's
    /// reader.
    fn put(opened: &Opened) -> Vec<u32> {
        let asked = opened.copied.try_iter();
        let times = asked.map(|ask| {
            assert_eq!((ask.with, &*ask.address), ("reads-it", "GATE01"), "asked");
            ask.times
        });
        times.collect()
    }

    #[test]
    fn p_puts_what_is_copied_into_a_cell_on_this_machine_and_normal_is_never_left() {
        let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
        opened.until("ready");
        // A desk with a clipboard, and a cell nothing says runs on
        // another machine: Ctrl+V would be the cell's own key.
        opened.window.clipboard.with = Some("reads-it");
        opened.type_in("p");
        assert_eq!(put(&opened), [1], "p asked the clipboard");
        // A count before it puts that often.
        opened.type_in("3p");
        opened.type_in("2P");
        assert_eq!(put(&opened), [3, 2], "a count's puts");
        assert_eq!(opened.window.modes.note, None, "a put said something");
        // Over a selection it is a change, which is said and puts
        // nothing.
        opened.type_in("vp");
        assert_eq!(put(&opened), [0; 0], "a put over a selection");
        notes(&opened, &["E21: Cannot make changes, 'modifiable' is off"]);
        // What the clipboard held reaches the cell as a paste.
        let words = clipboard::Held::Words("one \u{1b}two\n".to_owned());
        held_for(&mut opened, "GATE01", Ok(words));
        opened.until("got [one two]");
        assert_eq!(opened.window.modes.mode, Mode::Normal, "a put left normal");
    }

    #[test]
    fn p_says_why_where_nothing_can_be_put() {
        let cell = "echo the gate; read -r a; echo got [$a]; sleep 30";
        let mut opened = recorded_by(cell, "echo all said in $1; sleep 30");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        // Through ssh, or on no desk, there is no clipboard to read.
        opened.window.clipboard.with = None;
        opened.type_in("p");
        let unread = "the portal reads no clipboard where it runs";
        notes(&opened, &["nothing pasted", unread]);
        // A thread that has gone reads nothing.
        opened.window.clipboard.with = Some("reads-it");
        let (gone, _) = mpsc::channel();
        let asks = std::mem::replace(&mut opened.window.clipboard.asks, gone);
        opened.type_in("P");
        let gone = "the thread that reads the clipboard has gone";
        notes(&opened, &["nothing pasted", gone]);
        opened.window.clipboard.asks = asks;
        // A record is a page nothing changes: his editor's words
        // for a put there, and the clipboard isn't read.
        records(&mut opened);
        opened.type_in("p");
        notes(&opened, &["E21: Cannot make changes, 'modifiable' is off"]);
        assert_eq!(put(&opened), [0; 0], "a put was asked where none can go");
        // None of it reached the cell, which still waits on a line.
        runs(&mut opened, "q");
        back_at_the_gate(&mut opened, ":q");
        opened.gives();
        opened.type_in("kept");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got [kept]");
    }
}
