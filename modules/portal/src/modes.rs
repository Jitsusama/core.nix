//! Where a key goes, and what it does there. The window is modal as his
//! Neovim is over a terminal buffer: at rest every key is the cell's but
//! Escape, which stops the typing as it leaves Insert there, the cell's
//! own Escape being Shift+Escape; where a terminal can't tell those two
//! apart Escape reaches pi and Ctrl+\ Ctrl+N stops the typing;
//! and then the keys are the portal's own, in Vim's normal mode and its
//! command line (docs/design.md, Vi's Keys). One chord more is taken
//! from the cell, Alt+N: it takes the keys and does the leader's `n` in
//! one press, so the next cell that needs him is a key away from
//! inside a cell.
//!
//! Normal has a cursor of its own over the cell's screen and what has
//! scrolled off it, moved by the letters Vim moves one by, each after a
//! count where he types one, and the keys Vim scrolls a window by take
//! it with them; `f`, `F`, `t` and `T` go to a letter of its line
//! (modes/lettered.rs), and `%` to a bracket's other end. A key Vim
//! has that isn't here yet says so rather than doing half of what
//! Vim's does. Space is his leader there: it waits
//! for the verb's letter for as long as he likes, with each verb named
//! once it has waited as long as his editor's list of keys does, and
//! `f` opens the finder, whose keys are the ones his own finder takes
//! while he types into it; Escape there stops the typing, and its list
//! is then moved through by the keys his editor moves a cursor by.
//! `v` and `V` select from the cursor as his editor's visual mode does
//! (modes/selecting.rs), `o` goes to a selection's other end, and `y`
//! copies what's selected, after a register's name too where it
//! names the clipboard (modes/registered.rs).
//!
//! Long because each mode's keys are tested here beside them, a press
//! at a time.

use std::time::{Duration, Instant};

use alacritty_terminal::term::TermMode;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use terminal_kit::layout;

use crate::keys;
use crate::language;
use crate::verbs;

mod caret;
mod changing;
mod command;
mod ending;
mod history;
mod jumping;
mod lettered;
mod placed;
mod placing;
mod registered;
mod rows;
mod selecting;
mod suggests;
mod wheel;
mod yanking;

pub use jumping::Jump;
pub use selecting::{Object, Of, Span};
pub use suggests::{Row, Suggested};
pub use yanking::Taken;

/// How soon after the Return that gave a cell the keys another is the
/// same key held: longer than a held key waits before it first repeats,
/// here (modules/keyboard/repeat.nix) and as a Mac comes. A machine set
/// to wait longer types a held Return into the cell; and Return tapped
/// twice this fast is taken for one, the cost of not telling a tap
/// from a repeat where the terminal doesn't say which it is.
const HELD: Duration = Duration::from_millis(500);

/// How soon one repeat of a held key follows the last: longer than the
/// slowest a machine repeats, and shorter than anyone taps Return, so
/// Return tapped again after it was held is typed.
const REPEATS: Duration = Duration::from_millis(150);

/// How long a note has stood, from the frame that first drew it,
/// before a key typed into a cell takes it: long enough to read a
/// line that came while he typed, which a letter a fifth of a second
/// on would otherwise take unread (Joel, 2026-12-11: "i am not sure
/// if my latest sprout worked or not").
const READ: Duration = Duration::from_secs(3);

/// What the row under the bar says of Ctrl+Z pressed while a cell
/// has the keys: it is sent to no cell (keys.rs, `suspends`), and a
/// key that does nothing says why.
const UNSENT: [&str; 2] = [
    "Ctrl+Z not sent",
    "it would stop the session, and nothing here wakes one",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The keys go to the cell.
    Cell,
    /// The keys are the portal's: standing on the cell.
    Normal,
    /// The keys type a command of the portal's.
    Command(String),
    /// The keys type a pattern sought on the cell's screen, on from
    /// the cursor or, by `?`, back from it.
    Search { typed: String, back: bool },
    /// The keys type into the finder, and move its choice.
    Find(String),
    /// The keys move the finder's choice as his editor's move a
    /// cursor, through the cells that answer what was typed.
    Listed(String),
}

/// How the finder's choice moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// To the first found, as it does when what's typed changes.
    First,
    /// By rows, on where it's more than none.
    By(i32),
    /// To the cell the window shows, as a finder that floats as the
    /// window opens starts on the cell it floats over.
    Shown,
    /// By rows, round the list's ends, as `n` goes round a buffer's.
    Round(i32),
    /// By half pages of the list, on where it's more than none.
    Pages(i32),
    /// To a row by its number, the first being 1, as a count before
    /// `G` names a line.
    Row(u32),
}

/// How far the cell's screen moves through what scrolled off its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// By lines, back where it's more than none.
    Lines(i32),
    /// By half a screen, back or on, or by what a count last made
    /// of it.
    Half {
        back: bool,
    },
    /// By lines as half a screen goes, the cursor with the view, back
    /// where it's more than none: half a screen is as many from then
    /// on, as Vim's `scroll` is after a count.
    Along(i32),
    /// By screens, back where it's more than none.
    Screens(i32),
    Top,
    Bottom,
    /// To the line a count names, the oldest the screen keeps its
    /// first, as `G` and `g g` go to one after a count.
    Line(u32),
    /// To the line that many hundredths of the way down the screen's
    /// lines, as `%` goes to one after a count.
    Percent(u32),
    /// Not the cursor at all: the line it's on, put at a row of the
    /// view.
    Put(Put),
    /// The cursor alone, to a row of the view, which stays: so many
    /// rows from its first or from its last, or its middle one.
    Onto(Put, u32),
}

impl Move {
    /// Where `g g` goes: to the line its count names, or to the top.
    fn first(count: Option<u32>) -> Self {
        count.map_or(Self::Top, Self::Line)
    }
}

/// The row of the view a line is put on, each by Vim's own key for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Put {
    Top,
    Middle,
    Bottom,
}

impl Put {
    /// The row the second key of a pair begun by `z` names, if any.
    fn by(letter: char) -> Option<Self> {
        match letter {
            't' => Some(Self::Top),
            'z' => Some(Self::Middle),
            'b' => Some(Self::Bottom),
            _ => None,
        }
    }

    /// The row Vim's own key takes its cursor to, if it's one of the
    /// three that do.
    fn of(letter: char) -> Option<Self> {
        match letter {
            'H' => Some(Self::Top),
            'M' => Some(Self::Middle),
            'L' => Some(Self::Bottom),
            _ => None,
        }
    }
}

/// What's asked of the folds of a cell's screen, each by Vim's own
/// key for it: of the one the cursor is in, or of every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Close,
    Open,
    Toggle,
    CloseAll,
    OpenAll,
}

impl Fold {
    /// What the second key of a pair begun by `z` asks, if anything.
    fn by(letter: char) -> Option<Self> {
        match letter {
            'c' => Some(Self::Close),
            'o' => Some(Self::Open),
            'a' => Some(Self::Toggle),
            'M' => Some(Self::CloseAll),
            'R' => Some(Self::OpenAll),
            _ => None,
        }
    }
}

/// How Normal's cursor moves, each as Vim's key of the same work
/// moves one: by a square or a line, to a word's start or end or back
/// to the end of the one before, by Vim's small word or its big one,
/// to an end of its line or its
/// first letter, to the first letter of a line below or above as
/// Vim's `+`, `-` and `_` go, to the square of its line a count
/// names as Vim's `|` goes, by paragraphs, to the next line that holds nothing or the one before,
/// to a letter of its line, or to the other end of a bracket on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Down,
    Up,
    Right,
    WordOn,
    WordBack,
    WordEnd,
    BigWordOn,
    BigWordBack,
    BigWordEnd,
    WordEndBack,
    BigWordEndBack,
    LineStart,
    LineFirst,
    LineEnd,
    FirstBelow,
    FirstAbove,
    FirstHere,
    Column,
    ParagraphOn,
    ParagraphBack,
    Letter(Letter),
    Match,
}

/// A letter of the cursor's line to go to, as Vim's `f` goes onto the
/// next one typed after it: back along the line as `F` does, up to
/// the letter and no further as `t` and `T` do, and again as `;` and
/// `,` go to the letter kept, which pass one the cursor stands beside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter {
    pub letter: char,
    pub back: bool,
    pub till: bool,
    pub again: bool,
}

impl Motion {
    /// The motion a letter is Vim's key for; only those letters are
    /// ever asked of it.
    fn of(letter: char) -> Self {
        match letter {
            'h' => Self::Left,
            'j' => Self::Down,
            'k' => Self::Up,
            'l' => Self::Right,
            'w' => Self::WordOn,
            'b' => Self::WordBack,
            'e' => Self::WordEnd,
            'W' => Self::BigWordOn,
            'B' => Self::BigWordBack,
            'E' => Self::BigWordEnd,
            '0' => Self::LineStart,
            '^' => Self::LineFirst,
            '}' => Self::ParagraphOn,
            '{' => Self::ParagraphBack,
            '%' => Self::Match,
            '+' => Self::FirstBelow,
            '-' => Self::FirstAbove,
            '_' => Self::FirstHere,
            '|' => Self::Column,
            _ => Self::LineEnd,
        }
    }
}

/// What a search of the cell's screen is asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seek {
    /// What's typed so far is sought from where the search began, so
    /// each match shows as it's typed.
    Tries { said: String, back: bool },
    /// What was typed is kept as the pattern and its first match gone
    /// to; typed as nothing, the pattern kept before is sought again.
    Keeps { said: String, back: bool },
    /// The search being typed is given up.
    Drops,
    /// The pattern kept is gone on through, the way it was sought or
    /// the other, as many matches as the count before the key said.
    Again { turned: bool, times: u32 },
    /// The matches lit are put out until the pattern is sought again.
    Unlights,
    /// The word under the cursor is sought, on from it or back, as
    /// many matches as the count before the key said, and kept as
    /// the pattern.
    Word { back: bool, times: u32 },
    /// The same word is sought wherever it is, inside a longer word
    /// too, as Vim's `g*` and `g#` seek it.
    Part { back: bool, times: u32 },
    /// What's selected is sought as the word is, wherever it is, and
    /// kept as the pattern.
    Picked { back: bool, times: u32 },
}

/// The letters that move Normal's cursor, each Vim's own for it.
const MOVES: &str = "hjklwbeWBE0^$}{%+-_|";

/// The letter of a key that moves Normal's cursor: one of `MOVES`,
/// or an arrow, which is its letter's motion wherever the letter
/// moves, as Vim's is: Left is `h`, Down `j`, Up `k` and Right `l`,
/// after a count, while he selects and after `y` alike. Joel types
/// Colemak Mod-DH, where those four letters sit on no row of their
/// own (2026-12-10: "hjkl really don't work for me"). An arrow held
/// with any other key is none of them, as Vim's Shift and Ctrl with
/// one go by words, and one typed where a letter is waited for, as
/// after `f` or `m`, is no letter. The keys beside the arrows are
/// their letters so too, as his editor's are: Backspace is `h`,
/// Home `0` and End `$` (his portal's journal of 11 December 2026
/// holds Backspace twice said not to be here).
fn moving(key: &KeyEvent) -> Option<char> {
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    let alone = key.modifiers.is_empty();
    match key.code {
        KeyCode::Char(letter) if plain && MOVES.contains(letter) => Some(letter),
        KeyCode::Left | KeyCode::Backspace if alone => Some('h'),
        KeyCode::Down if alone => Some('j'),
        KeyCode::Up if alone => Some('k'),
        KeyCode::Right if alone => Some('l'),
        KeyCode::Home if alone => Some('0'),
        KeyCode::End if alone => Some('$'),
        _ => None,
    }
}

/// The most a count comes to, so one typed without end stays a number
/// a line can say.
const MOST: u32 = 99_999;

/// How a buffer was asked for by its number: his editor says of a
/// number no buffer has what is the asking's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    /// By a count before Ctrl+^.
    Key,
    /// By a count before `:b`.
    Line,
    /// By a count before `:bd`, which takes it off the list.
    Unlists,
}

impl Counted {
    /// What his editor says where no buffer has `number`.
    pub fn none(self, number: u32) -> String {
        match self {
            Self::Key => format!("E92: Buffer {number} not found"),
            Self::Line | Self::Unlists => "E16: Invalid range".to_owned(),
        }
    }
}

/// What a key did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// Bytes for the cell, as its terminal would send them.
    Send(Vec<u8>),
    /// Ctrl+V while the cell has the keys, which has pi paste what
    /// the clipboard holds: what the key sends the cell, and whether
    /// it was pressed rather than held on or let go. The window
    /// sends it on, or itself pastes what the clipboard here holds
    /// where the cell runs on another machine, whose clipboard is
    /// not the one he copied to (window/pasting.rs).
    Pastes {
        sent: Vec<u8>,
        pressed: bool,
    },
    /// Normal's cursor moves, as many times as the count before the
    /// key said, once where none was typed.
    Go(Motion, u32),
    /// Normal's cursor is put on a square of the window, where the
    /// mouse's button was pressed.
    Point {
        column: u16,
        row: u16,
    },
    Scroll(Move),
    /// A fold of the cell's screen is closed or opened, or every one.
    Fold(Fold),
    /// The cell's screen is searched.
    Seek(Seek),
    /// A selection begins at Normal's cursor, or the one standing
    /// becomes this kind.
    Select(Span),
    /// What's selected is copied to his clipboard.
    Yank,
    /// What `y` takes from Normal's cursor is copied to his
    /// clipboard, that many of it, with nothing selected first.
    Yanks(Taken, u32),
    /// What stands between Normal's cursor and a place it jumped
    /// from, or one he marked, is copied to his clipboard, as his
    /// editor's `y` and a key to a mark copy it.
    YanksTo(Jump),
    /// Normal's cursor goes to the selection's other end, which is
    /// then where it began.
    OtherEnd,
    /// The selection takes an object in, that many of it: the word
    /// under Normal's cursor, as his editor's `iw` and `aw` take it.
    Object(Object, u32),
    /// What was last selected on the cell's screen is selected again,
    /// as his editor's `gv` selects its last area again.
    Reselect,
    /// What the look he came to the cell shown for points at is
    /// opened, as his editor's `gx` opens what is under its cursor.
    Opens,
    /// The line says which cell is shown and how far down its lines
    /// his cursor is, as his editor's Ctrl+G says it of a buffer.
    Names,
    /// The line says the letter under his cursor and its number, as
    /// his editor's `ga` says them.
    Numbers,
    /// What is copied where he is goes into the cell shown, that
    /// often as one, as his editor's `p` puts a register into what
    /// runs in a terminal's buffer.
    Puts(u32),
    /// A selection of the finder's rows begins at its choice.
    Pick,
    /// The rows of the finder's list last selected are selected
    /// again, as his editor's `gv` selects its last area again.
    Repick,
    /// Rows of the finder's list are copied to his clipboard: those
    /// selected, or with none selected the chosen one and as many
    /// after it as make the count.
    Copy(u32),
    /// Joel is asked whether to close the cells among rows of the
    /// finder's list: those selected, or with none selected the
    /// chosen one and as many after it as make the count.
    End(u32),
    /// The cells he was asked about are closed: Return answered.
    Close,
    /// The cells last closed from the finder's list are brought
    /// back, whole, as his editor's `u` takes back one change: those
    /// of as many closes as the count before it says.
    Undo(u32),
    /// He is asked again as the last close from the finder's list
    /// asked, from the chosen row, as his editor's `.` does its last
    /// change again: over as many rows as that close took, or as the
    /// count before it says.
    Again(Option<u32>),
    /// The window closes; the cell runs on.
    Leave,
    /// The window closes and the portal installed now is started in
    /// its place on the cell shown, as `:restart` starts his editor
    /// again; the cell runs on.
    Restart,
    /// The finder's choice moves, over what's now typed.
    Choose(Step),
    /// What the finder's choice rests on is opened: a cell, or a list
    /// a level in.
    Open,
    /// The finder floats on the outline of the cell shown: the parts
    /// its screen falls into, the choice on the one he stands in.
    Outline,
    /// The finder floats on the portal's own keys, each under the
    /// place it works in.
    Keys,
    /// Normal's cursor goes to the start of the next part of the
    /// cell's screen, or of the part it's in and then the one before,
    /// as many parts on as the count before the key said.
    Part {
        back: bool,
        times: u32,
    },
    /// Normal's cursor goes through the places it jumped from, or
    /// back to the last of them.
    Jump(Jump),
    /// The square Normal's cursor is on is named by a small letter,
    /// as a mark of his own, or with none is kept as the place a
    /// jump was made from.
    Mark(Option<char>),
    /// The finder's list goes out a level, to the list that names
    /// each thing it lists.
    Out,
    /// The side of the row the finder's choice rests on is paged: on
    /// so many pages, or back where they're fewer than none.
    Side(i32),
    /// The cell shown before this one is opened, as an editor goes to
    /// its alternate buffer.
    Back,
    /// The cell shown before this one is opened by `:e#`, which with
    /// none before says what his editor says of `#` after `:e`.
    Alternate,
    /// The next cell that needs Joel is opened.
    Next,
    /// The buffer after the one shown is opened, by their numbers, or
    /// the one before, as an editor goes to its next buffer or its
    /// previous: the one so many on, round either end, where a count
    /// came with it.
    Along {
        back: bool,
        times: u32,
    },
    /// The first buffer is opened, or the last.
    Edge {
        last: bool,
    },
    /// The buffer a command named is opened: by its number, its
    /// address, its name or a part of its name.
    Named(String),
    /// The buffer of a number is opened, or taken off the list where
    /// it was asked for so, or the line says there is none in the
    /// words of how it was asked for.
    Numbered(u32, Counted),
    /// The cell a command named is opened, a buffer or not: by its
    /// address, its name or a part of its name.
    Edit(String),
    /// The buffer a command named, or the one shown where it named
    /// none, is taken off the list of them, its cell left running.
    Delete(String),
    /// The finder floats on the buffers, as `:ls` lists them.
    Buffers,
    /// The finder floats on every cell, as `:Explore` lists a folder.
    Browse,
    /// The finder floats on what cells point him at.
    Looks,
    /// What could finish the name being typed after a command is
    /// offered to the command line, which writes the first of them,
    /// or the last: every cell, or the buffers alone.
    Complete {
        said: String,
        back: bool,
        every: bool,
    },
    /// What could finish the name being typed after a command is
    /// listed over the command line, none of it written: every
    /// cell, or the buffers alone.
    Lists {
        said: String,
        every: bool,
    },
    /// What could finish the place being typed for new work is
    /// offered to the line that asks for it, which writes the first
    /// of them, or the last: what's typed so far, and whether he
    /// went back from it.
    Places {
        typed: String,
        back: bool,
    },
    /// What could finish the place being typed for new work is
    /// listed over the line that asks for it, or over the `:Sprout`
    /// line that names it, none of it written: what's typed so far.
    Fit {
        typed: String,
    },
    /// New work is started in a cell of its own, which the window
    /// opens once the node holds it: the work as he typed it, and
    /// the folder or place he named for it, where he named one.
    Sprout {
        words: String,
        place: Option<String>,
    },
    /// The record of a session takes the cell's place: all that was
    /// said in it from its first word, as a page the keys that move
    /// over a cell's screen move over. It is of the session shown,
    /// or of the buffer of the number he gave, whose cell may be
    /// long gone: its session's record outlives it.
    Record(Option<u32>),
    /// What the row under the bar has told him takes the cell's
    /// place, as a page of every note the oldest first; or, where
    /// `clear` is asked, it is all forgotten, as `:messages clear`
    /// forgets his editor's. A count before either makes it the
    /// `newest` so many that are shown, or that are kept.
    Messages {
        clear: bool,
        newest: Option<u32>,
    },
}

/// How the key that asked was last heard: pressed once, pressed again
/// as a held key repeats, or let go, after which a press of it is a
/// new one whenever it comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pressed {
    Once,
    Again,
    LetGo,
}

/// How far the two keys that leave a cell, Ctrl+\ then Ctrl+N, have
/// got while the window had the keys of a cell being opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaving {
    No,
    /// The last key typed ahead was the first of the two: the second,
    /// read once the cell is shown, is the pair's and nothing else's.
    /// Both read ahead are no more than typed ahead, since a cell is
    /// shown with the keys the window's whatever he pressed.
    Began,
}

/// Whose Escape is, by whether the window's terminal tells
/// Shift+Escape from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Escape {
    /// The window's: it takes the keys from the cell, and
    /// Shift+Escape is the Escape the cell is sent, from the cell and
    /// from Normal.
    Window,
    /// The cell's, every one, since the terminal can't tell the two
    /// apart: Ctrl+\ then Ctrl+N takes the keys.
    Cell,
}

#[derive(Debug)]
pub struct Modes {
    pub mode: Mode,
    /// A note for the moment, said until the next key, or until the
    /// counts change where it speaks of them: its parts, which the line
    /// joins with its separator.
    pub note: Option<Vec<String>>,
    /// The note a frame last drew, and when a frame first drew it:
    /// none while the line says none.
    read: Option<(Vec<String>, Instant)>,
    /// Whether the note says how many need him, and so is old once
    /// what the line would say in its place changes.
    counts: bool,
    /// Ctrl+\, held back until the next key says whether it began the
    /// way out of the cell or was the cell's own, and its release after
    /// it where the window's terminal says one.
    held: Vec<Event>,
    /// The key that gave the keys back to the cell, until it's let go:
    /// its press was the portal's, so the cell hears nothing more of it.
    gave: Option<KeyCode>,
    /// The first key of a pair, and when it was pressed.
    pair: Option<(char, Instant)>,
    /// The key that gave a cell the keys, asked for one to be opened or
    /// ended a command, when it was last heard and how, until another
    /// key is pressed or it's pressed anew. A terminal that says no
    /// repeats says a held key as presses, and what a cell does with a
    /// Return nobody can know: a cell that waits on Joel may be waiting
    /// for exactly that.
    asked: Option<(KeyCode, Instant, Pressed)>,
    /// When the node last said how a cell asked for is joined, or that
    /// it can't be, until another key is pressed: Joel can't have seen
    /// either in the half second after, whatever he pressed in it.
    unseen: Option<Instant>,
    /// When a key was last taken for nothing as typed ahead of the
    /// node's answer. What he was typing as the cell appeared is
    /// nobody's to its end, a pause of half a second: its tail, a
    /// Return among it, was meant no more for a cell unread than its
    /// head was.
    ahead: Option<Instant>,
    /// How far the two keys that leave a cell got among what was
    /// typed ahead of one being shown.
    leaving: Leaving,
    /// Whether the leader has waited long enough that its verbs are
    /// named, until a key ends its wait.
    lists: bool,
    /// The count typed so far, until the key it's for is pressed.
    count: Option<u32>,
    /// The letter of a line last gone to and how, which `;` and `,`
    /// go to again, on whatever line the cursor is by then.
    letter: Option<Letter>,
    /// What was typed in the finder whose list a command line stands
    /// over, until that line ends: `:q` there closes the finder, as
    /// it closes the window his cursor is in and no other.
    over: Option<String>,
    /// What the menu's keys are going through on the command line,
    /// from the first of them pressed until any other key.
    completing: Option<command::Completing>,
    /// The lines he ran on the command line, which its keys go
    /// back through (modes/history.rs).
    history: history::History,
    /// What he sought on the search line, gone back through there.
    sought: history::History,
    /// The work whose place the command line is asking for, while
    /// it asks (modes/placing.rs).
    placing: Option<String>,
    /// The kind of selection standing on the cell's screen, while
    /// one does.
    selects: Option<Span>,
    /// Whether rows of the finder's list are being selected, from
    /// the one `V` was pressed on to the chosen one.
    rows: bool,
    /// What the window last listed as able to finish the name typed
    /// after a command (modes/suggests.rs).
    listed: Option<suggests::Listed>,
    /// Where the caret stands in the line being typed: a command, a
    /// place or a pattern sought (modes/caret.rs).
    caret: caret::Caret,
    /// Until when what was last copied stays lit, where it still is.
    flash: Option<Instant>,
    /// What a `y` that waits for what to copy was pressed with,
    /// read only while it's the pair's first key (modes/yanking.rs),
    /// or the count typed before a register's mark while that waits.
    yank: yanking::Waiting,
    /// The operator that waits with it: `y`, or one that would
    /// change what it works on (modes/changing.rs).
    operator: char,
    /// The register named after its mark, while a copy's key is
    /// waited for (modes/registered.rs).
    register: Option<char>,
    /// What the line asks while it asks whether to close cells, until
    /// his next key answers it or lets it go (modes/ending.rs).
    ending: Option<Vec<String>>,
    /// Whose Escape is in the window's terminal.
    escape: Escape,
}

impl Default for Modes {
    /// A window at rest once its cell has the keys. No window opens
    /// so: [`Modes::telling`] is how one does.
    fn default() -> Self {
        Self {
            mode: Mode::Cell,
            note: None,
            read: None,
            counts: false,
            held: Vec::new(),
            gave: None,
            pair: None,
            asked: None,
            unseen: None,
            ahead: None,
            leaving: Leaving::No,
            lists: false,
            count: None,
            letter: None,
            over: None,
            completing: None,
            history: history::History::default(),
            sought: history::History::default(),
            placing: None,
            selects: None,
            rows: false,
            listed: None,
            caret: caret::Caret::default(),
            flash: None,
            yank: (None, None),
            operator: 'y',
            register: None,
            ending: None,
            escape: Escape::Window,
        }
    }
}

impl Modes {
    /// A window as it opens, in a terminal that `tells` Shift+Escape
    /// from Escape or one that can't: the keys are the window's, in
    /// Normal, as a terminal's buffer opens in his editor, and i, a
    /// or Return gives them to the cell (Joel, 2026-12-10: "i want
    /// buffers to start in normal mode").
    pub fn telling(tells: bool) -> Self {
        let escape = if tells { Escape::Window } else { Escape::Cell };
        Self {
            mode: Mode::Normal,
            escape,
            ..Self::default()
        }
    }

    /// Whether the window's terminal tells Shift+Escape from Escape.
    fn tells(&self) -> bool {
        self.escape == Escape::Window
    }

    /// Takes one thing the window's terminal said, a key, a paste, a
    /// change of focus or what the mouse did, and says what it does. `cell` is the modes the
    /// cell has its terminal in, by which anything sent to it is spelt.
    pub fn take(&mut self, event: &Event, cell: TermMode, now: Instant) -> Vec<Does> {
        // A finder kept under a command line goes with that line,
        // however the line ended, and so does a place it asked for.
        if !matches!(self.mode, Mode::Command(_)) {
            self.over = None;
            self.placing = None;
        }
        if let Event::Mouse(pointed) = event {
            return self.pointed(*pointed, cell);
        }
        let Event::Key(key) = event else {
            // A paste into the finder or onto the command line is
            // typed there, as far as its first line: an address is
            // most often given by one.
            let finds = matches!(self.mode, Mode::Find(_));
            if let (Mode::Find(typed) | Mode::Command(typed), Event::Paste(pasted)) =
                (&mut self.mode, event)
            {
                // A line ends as any terminal ends one, a tab parts
                // two words as a space does, and what the kit keeps
                // from a terminal is left out before the first line is
                // looked for, by the kit's own list of it: so an
                // address that reads right is the address typed.
                let ended = pasted.replace('\r', "\n");
                let drawn = layout::drawn(&ended);
                let line = drawn
                    .split('\n')
                    .map(str::trim)
                    .find(|line| !line.is_empty());
                // A paste that types nothing moves nothing.
                let Some(line) = line else {
                    return Vec::new();
                };
                if finds {
                    typed.push_str(line);
                    return vec![Does::Choose(Step::First)];
                }
                // On the command line it's typed where the caret is.
                typed.insert_str(self.caret.at(typed), line);
                return self.pasted();
            }
            // A paste is the cell's only while the keys are. Where
            // the focus is the window tells it (window/focus.rs).
            let passes = self.mode == Mode::Cell && matches!(event, Event::Paste(_));
            return keys::typed(event, cell)
                .filter(|_| passes)
                .map(Does::Send)
                .into_iter()
                .collect();
        };
        let pressed = key.kind != KeyEventKind::Release;
        // What a copy left lit is put out by the next key pressed,
        // and that key alone answers an ask to close cells: the line
        // asks it, and every key pressed takes the line's words.
        let answers = self.asks_an_end();
        if pressed {
            self.flash = None;
        }
        let escape = keys::cells_escape(key, self.tells());
        let does = match self.mode {
            Mode::Cell => self.typing(event, key, cell, now),
            // The cell's Escape, sent from Normal too: what pi is
            // doing is cancelled with the keys still the window's.
            // Pressed, it ends a key half given and takes the line's
            // words as Escape does there; a selection stands.
            Mode::Normal if escape.is_some() => {
                let ends = match &escape {
                    Some(Event::Key(alone)) if pressed => self.normal(alone, now),
                    _ => Vec::new(),
                };
                let sent = escape.as_ref().and_then(|escape| keys::typed(escape, cell));
                ends.into_iter().chain(sent.map(Does::Send)).collect()
            }
            _ if !pressed => Vec::new(),
            Mode::Normal => match self.selects {
                Some(span) => self.selecting(key, now, span),
                None => self.normal(key, now),
            },
            Mode::Command(_) => self.command(key, now),
            Mode::Search { .. } => self.search(key, now),
            Mode::Find(_) => self.find(key, now),
            Mode::Listed(_) => match self.answers_an_end(answers, key, now) {
                Some(does) => does,
                None => self.listed(key, now),
            },
        };
        self.selected_on(None);
        does
    }

    /// Whether a key is nobody's, in any mode, so the window takes it
    /// for nothing. One is the key that gave a cell the keys or asked
    /// for one, still held: a repeat the terminal says is one, a press
    /// that follows the last as a held key's repeat would, or its
    /// release, after which it's held no more but is still the key
    /// that asked. The other is that key, or any Return, read in the
    /// half second after the node's answer, which Joel can't have
    /// seen, and with them a paste and any Escape a cell would be
    /// sent, pressed to call off an opening that had just ended.
    /// Return counts under any modifier, as it chooses a cell under
    /// each; any other key pressed ends both. And all that's typed or
    /// pasted is nobody's that goes on what was typed ahead of the
    /// node's answer, or on from that Escape, until half a second
    /// passes with none. The keys that take the keys from a cell are
    /// never nobody's, Escape and Ctrl+\ then Ctrl+N: they reach
    /// no cell, and taken for nothing would leave what follows typed
    /// into the cell he believes he took them from. Alt+N takes them
    /// too, from a cell and in Normal, so pressed anew there it's
    /// never nobody's either, however soon after the node's answer:
    /// it goes on to the next, as the leader and its letter pressed
    /// again do. Held, or where the terminal says no key let go, it's
    /// the key that asked, as the leader's letter is; and under the
    /// finder or a command it takes nothing, so it's a key like any.
    pub fn still_held(&mut self, event: &Event, now: Instant) -> bool {
        let since = |then: Instant| now.saturating_duration_since(then);
        let typed = match event {
            Event::Key(key) => key.kind != KeyEventKind::Release,
            Event::Paste(_) => true,
            _ => return false,
        };
        let key = match event {
            Event::Key(key) => Some(key),
            _ => None,
        };
        let takes = |key: &KeyEvent| !self.held.is_empty() && keys::ends_leaving(key);
        let next = |key: &KeyEvent| {
            let anew = !self.asker(key) || matches!(self.asked, Some((.., Pressed::LetGo)));
            keys::asks_next(key) && anew && matches!(self.mode, Mode::Cell | Mode::Normal)
        };
        let stops = |key: &KeyEvent| keys::stops_typing(key, self.tells());
        if key.is_some_and(|key| stops(key) || takes(key) || next(key)) {
            self.called_off();
            return false;
        }
        let began = self.leaving == Leaving::Began;
        if key.is_some_and(|key| began && keys::ends_leaving(key)) {
            // The pair's first key was read as the cell opened, and its
            // second finds the keys the window's, as they asked: it is
            // no key of Normal's, as it isn't in his editor.
            self.called_off();
            self.mode = Mode::Normal;
            return true;
        }
        if typed && began {
            self.leaving = Leaving::No;
        }
        // The key that asked, let go, is held no more, whatever its
        // release is taken for: pressed again as the cell opened, it
        // may be let go only after the answer, among what was typed
        // ahead, and its next press is then a press anew.
        if let Some(key) = key.filter(|key| key.kind == KeyEventKind::Release)
            && self.asker(key)
            && let Some((_, _, pressed)) = self.asked.as_mut()
        {
            *pressed = Pressed::LetGo;
        }
        if let Some(last) = self.ahead {
            if since(last) <= HELD {
                // A key the terminal held from before is stamped with
                // when the window began: the count goes on from the
                // later of the two, never back to it.
                self.ahead = typed.then_some(last.max(now)).or(self.ahead);
                // No cell has the keys while this stands, since none
                // is shown with them, so nothing typed is kept for it.
                if typed {
                    self.held.clear();
                }
                return true;
            }
            // Nor is Ctrl+\ sent that was typed ahead and left alone.
            self.ahead = None;
            self.held.clear();
        }
        let Event::Key(key) = event else {
            return self.unseen.is_some_and(|answered| since(answered) <= HELD);
        };
        let again = self.asker(key);
        if key.kind == KeyEventKind::Release {
            if let Some((_, _, pressed)) = self.asked.as_mut().filter(|_| again) {
                *pressed = Pressed::LetGo;
            }
            return again;
        }
        // The Escape that takes the keys never comes this far.
        let escape = key.code == KeyCode::Esc;
        if !again && !escape && key.code != KeyCode::Enter {
            self.asked = None;
            self.unseen = None;
            return false;
        }
        let unseen = self.unseen.is_some_and(|answered| since(answered) <= HELD);
        if unseen && escape {
            // He was calling the opening off, so what he types on from
            // it was meant for the cell he left.
            self.ahead = Some(now);
        }
        let repeats = again
            && self.asked.is_some_and(|(_, last, pressed)| match pressed {
                Pressed::LetGo => false,
                Pressed::Once => key.kind == KeyEventKind::Repeat || since(last) <= HELD,
                Pressed::Again => key.kind == KeyEventKind::Repeat || since(last) <= REPEATS,
            });
        self.asked = (unseen || repeats).then_some((key.code, now, Pressed::Again));
        self.unseen = self.unseen.filter(|_| unseen);
        unseen || repeats
    }

    /// Notes a key or a paste heard while a cell is being opened,
    /// which the window takes for nothing: it asks nothing new and
    /// reaches neither cell. A key pressed, under whatever modifiers,
    /// is typed ahead as a paste is, and so is what's typed on from it
    /// and each repeat of it held; the key that asked, let go, is held
    /// no more. Alt+N pressed asks for no cell more while one opens.
    /// The key that asked, let go and pressed again, is the key that
    /// asked once more: kept down past the answer, its repeats ask
    /// for no cell after the one just shown.
    pub fn waited(&mut self, event: &Event, now: Instant) {
        let Event::Key(key) = event else {
            self.ahead = Some(now);
            if self.leaving == Leaving::Began {
                self.leaving = Leaving::No;
            }
            return;
        };
        if key.kind == KeyEventKind::Release {
            let asker = self.asker(key);
            if let Some((_, _, pressed)) = self.asked.as_mut().filter(|_| asker) {
                *pressed = Pressed::LetGo;
            }
            return;
        }
        let asker = self.asker(key);
        if let Some((_, last, pressed @ Pressed::LetGo)) = self.asked.as_mut().filter(|_| asker) {
            (*last, *pressed) = (now, Pressed::Once);
        }
        self.ahead = Some(now);
        self.leaving = if keys::starts_leaving(key) {
            Leaving::Began
        } else {
            Leaving::No
        };
    }

    /// Calls off what was held of an opening, as Escape leaves it
    /// unopened or as he takes the keys from the cell opened: the keys
    /// after it are his, for the window or the cell still shown.
    pub fn called_off(&mut self) {
        self.asked = None;
        self.unseen = None;
        self.ahead = None;
        self.leaving = Leaving::No;
    }

    /// Whether a key is the one that asked: Return under any modifier,
    /// as it chooses a cell under each, and a letter only as the leader
    /// takes it, since under Ctrl it's another key with work of its
    /// own, or as Alt+N, which asks for what the leader's `n` does.
    fn asker(&self, key: &KeyEvent) -> bool {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let as_asked = plain || keys::is_next(key);
        self.asked
            .is_some_and(|(asked, ..)| asked == key.code && (as_asked || asked == KeyCode::Enter))
    }

    /// Notes when the node said how the cell asked for is joined, or
    /// that it can't be: the key that asked, and every Return, read in
    /// the half second after was pressed before Joel could have seen
    /// either. A key heard later than now, by the terminal's clock, is
    /// counted from.
    pub fn answered(&mut self, now: Instant) {
        let last = self.asked.map_or(now, |(_, last, _)| last);
        self.unseen = Some(last.max(now));
    }

    /// Notes that the window opened on a cell Joel didn't name: what he
    /// typed as it started was meant for no cell he had read, so it's
    /// nobody's as what's typed ahead of the node's answer is, to its
    /// end.
    pub fn opened_unnamed(&mut self, now: Instant) {
        self.ahead = Some(now);
    }

    /// Keeps the keys with the window as a cell it asked for is shown,
    /// as the leader's ways between cells do: what was said of opening
    /// it is done with.
    pub fn keep(&mut self) {
        self.mode = Mode::Normal;
        self.rows = false;
        self.note = None;
        self.counts = false;
        self.unled();
    }

    /// Ends a leader's wait, the naming of its verbs with it, and a
    /// count typed for a key that never came.
    fn unled(&mut self) {
        self.pair = None;
        self.lists = false;
        self.count = None;
    }

    /// When the window is to be woken with nothing else heard: once
    /// the leader has waited as long as its verbs wait to be named,
    /// or what was copied has been lit as long as his editor lights it.
    pub fn wakes(&self) -> Option<Instant> {
        self.names().into_iter().chain(self.flash).min()
    }

    /// When the leader's verbs are to be named, while it waits unnamed.
    fn names(&self) -> Option<Instant> {
        match self.pair {
            Some((' ', pressed)) if !self.lists => Some(pressed + language::which_key()),
            _ => None,
        }
    }

    /// Names the leader's verbs where it has waited that long by `now`,
    /// and puts out what a copy left lit once its moment has passed.
    pub fn woke(&mut self, now: Instant) {
        self.lists |= self.names().is_some_and(|at| now >= at);
        self.selected_on(Some(now));
    }

    /// What was typed in the finder a command line now stands over.
    pub fn under(&self) -> Option<&str> {
        match self.mode {
            Mode::Command(_) => self.over.as_deref(),
            _ => None,
        }
    }

    /// The mode a command line gives way to: the finder's list where
    /// it stood over one, and normal otherwise.
    fn ended(&mut self) -> Mode {
        self.over.take().map_or(Mode::Normal, Mode::Listed)
    }

    /// Whether the first key of a pair that goes to another cell is
    /// waiting for its second: the leader, or a bracket.
    pub fn goes(&self) -> bool {
        matches!(self.pair, Some((' ' | ']' | '[', _)))
    }

    /// Whether a key of his waits for the next: a count, a pair's
    /// first key, which a register's mark and its name are too, or
    /// Ctrl+\ held back over a cell.
    pub fn waits(&self) -> bool {
        self.count.is_some() || self.pair.is_some() || !self.held.is_empty()
    }

    /// How far into the line being typed its caret stands, which is
    /// the line's end until a key moves it (modes/caret.rs).
    pub fn caret(&self) -> usize {
        match &self.mode {
            Mode::Command(typed) | Mode::Search { typed, .. } => self.caret.at(typed),
            _ => 0,
        }
    }

    /// Whether the leader's verbs are named now.
    pub fn lists(&self) -> bool {
        self.lists
    }

    /// Stands on the cell with a note that says how many need him,
    /// which is the news only until that changes.
    pub fn stand_on_the_counts(&mut self, note: &[&str]) {
        self.stand(note);
        self.counts = true;
    }

    /// Hears that what the line says in a note's place has changed: a
    /// note that spoke of it is old, and any other stays.
    pub fn counted(&mut self) {
        if std::mem::take(&mut self.counts) {
            self.note = None;
        }
    }

    /// Stands on the cell with a note to say, as a finder that couldn't
    /// open does.
    pub fn stand(&mut self, note: &[&str]) {
        self.mode = Mode::Normal;
        // A selection was of the screen he stood on until now, and
        // one of rows of a list that floats no more.
        self.selects = None;
        self.rows = false;
        self.note = Some(parts(note));
        self.counts = false;
        // A leader left waiting was for the keys as they were, and so
        // was a way out of the cell half pressed.
        self.unled();
        self.held.clear();
    }

    fn typing(&mut self, event: &Event, key: &KeyEvent, cell: TermMode, now: Instant) -> Vec<Does> {
        let send = |event: &Event| {
            // Ctrl+Z is no cell's, pressed, held on or let go.
            let sent = keys::typed(event, cell).filter(|_| !keys::suspends(event))?;
            Some(match keys::pastes(event) {
                Some(pressed) => Does::Pastes { sent, pressed },
                None => Does::Send(sent),
            })
        };
        if keys::suspends(event) && key.kind == KeyEventKind::Press {
            // A note of how many need him stands only in Normal, so
            // none is under this one.
            self.note = Some(parts(&UNSENT));
        }
        if keys::is_next(key) {
            // Its release is nobody's: the cell never heard it pressed.
            if key.kind == KeyEventKind::Release {
                return vec![];
            }
            // One chord for the two it stands for: the keys are taken
            // from the cell, and the leader's n is done. The keys stay
            // the window's over the cell it opens, as they do after
            // that n, so nothing typed reaches a cell he hasn't read.
            self.held.clear();
            self.gave = None;
            self.mode = Mode::Normal;
            self.asked = Some((key.code, now, Pressed::Once));
            return vec![Does::Next];
        }
        if self.gave == Some(key.code) {
            match key.kind {
                // Pressed anew, it's the cell's own key.
                KeyEventKind::Press => self.gave = None,
                KeyEventKind::Repeat => return vec![],
                KeyEventKind::Release => {
                    self.gave = None;
                    return vec![];
                }
            }
        }
        if keys::stops_typing(key, self.tells()) {
            self.held.clear();
            self.mode = Mode::Normal;
            return vec![];
        }
        // Shift+Escape is sent as the Escape it stands for.
        let escape = keys::cells_escape(key, self.tells());
        let event = escape.as_ref().unwrap_or(event);
        if !self.held.is_empty() {
            if keys::ends_leaving(key) {
                self.held.clear();
                self.mode = Mode::Normal;
                return vec![];
            }
            // A release while Ctrl+\ is held is its own, for a terminal
            // that says one, and is held with it: sent now, the cell
            // would hear a key let go that it never heard pressed.
            if key.kind == KeyEventKind::Release {
                self.held.push(event.clone());
                return vec![];
            }
            let held = std::mem::take(&mut self.held);
            let both = held.iter().chain([event]).filter_map(send).collect();
            return self.typed_on(key, both, now);
        }
        if keys::starts_leaving(key) {
            self.held.push(event.clone());
            return vec![];
        }
        self.typed_on(key, send(event).into_iter().collect(), now)
    }

    /// Lets the line's note go as a key he pressed is sent to the
    /// cell, once it has stood long enough to be read: he has typed
    /// on past it, and `:messages` keeps what it said (Joel,
    /// 2026-12-11: "now i have the feedback and it does not go
    /// away"). One no frame has drawn yet stands, as he can't have
    /// read it. A key let go takes nothing, since it may have been
    /// pressed before the note was said, and neither does one the
    /// cell is sent nothing of.
    fn typed_on(&mut self, key: &KeyEvent, sent: Vec<Does>, now: Instant) -> Vec<Does> {
        let stood = self.read.as_ref().is_some_and(|(drawn, first)| {
            self.note.as_ref() == Some(drawn) && now.saturating_duration_since(*first) >= READ
        });
        if stood && key.kind != KeyEventKind::Release && !sent.is_empty() {
            self.note = None;
            self.counts = false;
        }
        sent
    }

    /// Hears that a frame was drawn with the note as it stands now:
    /// one the frame before didn't show is first read from `now`.
    pub fn drawn(&mut self, now: Instant) {
        let same = |(drawn, _): &(Vec<String>, Instant)| self.note.as_ref() == Some(drawn);
        if !self.read.as_ref().is_some_and(same) {
            self.read = self.note.clone().map(|note| (note, now));
        }
    }

    /// Normal's six keys of a search: `/` and `?` begin one to be
    /// typed, on from the cursor or back, `n` and `N` go on with the
    /// last, the way it was sought or the other, and `*` and `#` seek
    /// the word under the cursor, on or back; a count goes that many
    /// matches.
    fn seeks(&mut self, key: char, count: Option<u32>) -> Vec<Does> {
        let times = count.unwrap_or(1);
        let seek = match key {
            'n' | 'N' => Seek::Again {
                turned: key == 'N',
                times,
            },
            '*' | '#' => Seek::Word {
                back: key == '#',
                times,
            },
            way => {
                let (typed, said, back) = (String::new(), String::new(), way == '?');
                self.mode = Mode::Search { typed, back };
                self.caret.ends();
                Seek::Tries { said, back }
            }
        };
        vec![Does::Seek(seek)]
    }

    /// Takes a pair's first key, which waits for its second. A count
    /// goes with it but after a bracket, whose pair with itself goes
    /// that many parts on, after `g`, whose pair with itself goes to
    /// the line of that number, after `z`, whose keys that put a line
    /// at a row put that one, after a key to a letter of the line,
    /// which goes to that many on, and after the key an object begins
    /// with, which takes that many. Nothing is said of the key waiting
    /// or of the count it keeps: his editor's `showcmd` is off, so it
    /// draws a command half typed nowhere, and a row that printed one
    /// read as another program's (Joel, 2026-12-12: "in normal mode
    /// wheen it prints out command sequences").
    fn waits_on(&mut self, pair: char, count: Option<u32>, now: Instant) {
        self.pair = Some((pair, now));
        self.count = count.filter(|_| "][gzfFtTia".contains(pair));
    }

    /// Gives the keys back to the cell, the view on its screen's
    /// newest. Return is kept as the key that asked, since what a cell
    /// does with a Return held nobody can know.
    fn gives(&mut self, code: KeyCode, now: Instant) -> Vec<Does> {
        self.mode = Mode::Cell;
        self.gave = Some(code);
        if code == KeyCode::Enter {
            self.asked = Some((code, now, Pressed::Once));
        }
        vec![Does::Scroll(Move::Bottom)]
    }

    /// Gives the keys to a list floated by a key of its own or by a
    /// command, and floats it: the keys are the list's from the first,
    /// as they are in the window such a key opens in his editor, an
    /// outline's or a help page's, where nothing is typed until he
    /// asks to.
    fn floated(&mut self, floats: Does) -> Vec<Does> {
        self.mode = Mode::Listed(String::new());
        vec![floats]
    }

    /// Says that a key which made no pair with the one waiting isn't
    /// here, by both keys; Escape ends a pair and says nothing.
    fn spends(&mut self, pair: char, code: KeyCode, named: &str) {
        if code != KeyCode::Esc {
            self.note = Some(not_here(&format!("{pair} {named}")));
        }
    }

    /// Takes a figure as the start of a count or as more of one, and
    /// says nothing of it, as his editor says nothing of a count half
    /// typed ([`Self::waits_on`]).
    fn counts_on(&mut self, figure: char, count: Option<u32>) {
        let counted = count.unwrap_or(0).saturating_mul(10);
        let counted = counted.saturating_add(figure.to_digit(10).unwrap_or(0));
        self.count = Some(counted.min(MOST));
    }

    /// Whether a key is one of a count's, and takes it as one: a
    /// figure begins a count or goes on with one, said on the row
    /// under the line, where Vim says one, and 0 begins none, since
    /// alone it's the key to a line's start; and Delete after a
    /// count takes its last figure back and says nothing, as his
    /// editor's does, so `3 4 Delete j` goes down three lines and
    /// `3 Delete j` one (Neovim 0.12.6).
    fn counts_by(&mut self, key: &KeyEvent, count: Option<u32>) -> bool {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        match (key.code, count) {
            (KeyCode::Char(figure @ '0'..='9'), _)
                if plain && (figure != '0' || count.is_some()) =>
            {
                self.counts_on(figure, count);
            }
            (KeyCode::Delete, Some(count)) if key.modifiers.is_empty() => {
                self.count = Some(count / 10).filter(|left| *left > 0);
            }
            _ => return false,
        }
        true
    }

    /// What a key that goes from one buffer to another does, where
    /// it's one: his own keys for `:bn` and `:bp`, his editor's for
    /// `:bfirst` and `:blast` beside them, and Vim's own key
    /// for the buffer he was in before, which with a count is the
    /// buffer of that number. A terminal says that key as Ctrl+^ or
    /// as Ctrl+6, with Shift held or not, as Vim takes either. Each
    /// is held as the leader's letters are: held, it would say it
    /// isn't here over the cell opened.
    fn between(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Does> {
        let held = key.modifiers.difference(KeyModifiers::SHIFT);
        let does = match (first, key.code) {
            (Some(way @ (']' | '[')), KeyCode::Char('b')) if held.is_empty() => Does::Along {
                back: way == '[',
                times: count.unwrap_or(1),
            },
            (Some(way @ (']' | '[')), KeyCode::Char('B')) if held.is_empty() => {
                Does::Edge { last: way == ']' }
            }
            (None, KeyCode::Char('^' | '6')) if held == KeyModifiers::CONTROL => {
                count.map_or(Does::Back, |count| Does::Numbered(count, Counted::Key))
            }
            _ => return None,
        };
        self.asked = Some((key.code, now, Pressed::Once));
        Some(does)
    }

    /// Whether a key begins typing, as one of Vim's does on a line:
    /// `i`, `a` and Return, `I` and `A` as the two (his portal's
    /// journal of 11 December 2026 holds `I` twice and `g i` once
    /// said not to be here as he went to type), and `i` or `I` after
    /// a `g`, Vim's pairs to type on where he last typed and at a
    /// line's first column, which over a cell are both its one
    /// prompt. Either pair types nothing while he selects, as his
    /// editor's doesn't, and is spent there as one of no work.
    /// Insert is his editor's `i`, after a count too; while he
    /// selects, or held with Shift, it begins nothing there.
    fn types(&self, first: Option<char>, key: &KeyEvent) -> bool {
        let begins = match first {
            Some('g') => matches!(key.code, KeyCode::Char('i' | 'I')) && self.selects.is_none(),
            Some(_) => false,
            None if key.code == KeyCode::Insert => {
                key.modifiers.is_empty() && self.selects.is_none()
            }
            None => matches!(
                key.code,
                KeyCode::Char('i' | 'a' | 'I' | 'A') | KeyCode::Enter
            ),
        };
        begins && key.modifiers.difference(KeyModifiers::SHIFT).is_empty()
    }

    fn normal(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        self.note = None;
        self.counts = false;
        // A key ends the leader's wait and the naming of its verbs,
        // but for the leader itself, held or pressed again.
        let led = self.pair.filter(|(first, _)| *first == ' ');
        let listed = std::mem::take(&mut self.lists);
        // A count is for the next key alone, whatever that key is.
        let count = self.count.take();
        // A pair's first key waits for its second as long as he likes,
        // as Vim's own pairs do: only a key he mapped gives up after
        // his `timeoutlen`, and none of these is one.
        let first = self.pair.take().map(|(first, _)| first);
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let scrolls = scrolls(key, count);
        let between = self.aside(first, key, count, now);
        match (first, key.code) {
            (Some(' '), KeyCode::Esc) => vec![],
            (Some(' '), KeyCode::Char('f')) if plain => {
                self.mode = Mode::Find(String::new());
                vec![Does::Choose(Step::First)]
            }
            (Some(' '), KeyCode::Char('w')) | (Some('Z'), KeyCode::Char('Z')) if plain => {
                vec![Does::Leave]
            }
            (Some(' '), KeyCode::Char(verb @ ('b' | 'n'))) if plain => {
                // Held, the letter would say it isn't here over the
                // cell opened.
                self.asked = Some((key.code, now, Pressed::Once));
                vec![if verb == 'b' { Does::Back } else { Does::Next }]
            }
            // His editor's key for every key there, and Vim's own
            // for its help.
            (Some(' '), KeyCode::Char('?')) | (None, KeyCode::F(1)) if plain => {
                self.floated(Does::Keys)
            }
            (Some(' '), code) if code != KeyCode::Char(' ') || !plain => {
                let not_here = format!("Space {} not here", named(key));
                self.note = Some([not_here].into_iter().chain(verbs::on_a_line()).collect());
                vec![]
            }
            // The chord that does the leader's n from a cell does it
            // here too, so one key goes on from cell to cell.
            (_, KeyCode::Char('n')) if keys::asks_next(key) => {
                self.asked = Some((key.code, now, Pressed::Once));
                vec![Does::Next]
            }
            // From one buffer to another, and to a letter (`aside`).
            _ if between.is_some() => between.unwrap_or_default(),
            // Vim's own key for a page's outline.
            (Some('g'), KeyCode::Char('O')) if plain => self.floated(Does::Outline),
            // And its four for the cursor's word and the word before,
            // and its pair for the letter under the cursor.
            (Some('g'), KeyCode::Char(to)) if plain && "*#eEa".contains(to) => after_g(to, count),
            // And its pair for the last selection again, which takes
            // no count there either: one typed is spent.
            (Some('g'), KeyCode::Char('v')) if plain => vec![Does::Reselect],
            // And its pair for what is under the cursor, which here
            // is what the cell shown points him at.
            (Some('g'), KeyCode::Char('x')) if plain => vec![Does::Opens],
            // His editor's key for which file he is in: no bar need
            // name the cell for him to know it.
            (None, KeyCode::Char('g')) if controlled(key) => vec![Does::Names],
            // Every key of Vim's that begins typing on a line types
            // here, since a cell has one place to type (`types`).
            _ if self.types(first, key) => self.gives(key.code, now),
            // Vim's own keys from heading to heading of a page, which
            // here go from part to part of the cell's screen.
            (Some(way @ (']' | '[')), KeyCode::Char(again)) if plain && again == way => {
                let (back, times) = (way == '[', count.unwrap_or(1));
                vec![Does::Part { back, times }]
            }
            // Vim's own keys for where in the view the cursor's line
            // is, the cursor left on it, or a count's line.
            (Some('z'), KeyCode::Char(row)) if plain && Put::by(row).is_some() => {
                placed(Put::by(row), count)
            }
            // Vim's own keys for the folds of a page, which here are
            // the boxes of the cell's screen.
            (Some('z'), KeyCode::Char(fold)) if plain && Fold::by(fold).is_some() => {
                Fold::by(fold).map(Does::Fold).into_iter().collect()
            }
            // A key that makes no pair with the one waiting ends the
            // pair and is spent with it, the count too, as Vim's is:
            // `3g5j` there goes down one line, not thirty-five.
            (Some(pair @ ('g' | 'Z' | 'z' | ']' | '[')), code)
                if !plain || code != KeyCode::Char(pair) =>
            {
                self.spends(pair, code, &named(key));
                vec![]
            }
            // Space held, or pressed again, is the leader waiting still.
            (_, KeyCode::Char(' ')) if plain => {
                // Its verbs are named once it has waited, counted from
                // its first press, so held it's waiting all the same.
                self.pair = Some((' ', led.map_or(now, |(_, pressed)| pressed)));
                self.lists = listed;
                vec![]
            }
            (Some('g'), KeyCode::Char('g')) if plain => vec![Does::Scroll(Move::first(count))],
            (_, KeyCode::Char(pair @ ('g' | 'Z' | 'z' | ']' | '['))) if plain => {
                self.waits_on(pair, count, now);
                vec![]
            }
            // A figure of a count, or the key that takes one back.
            _ if self.counts_by(key, count) => vec![],
            _ if !moved(key, count).is_empty() => moved(key, count),
            (_, KeyCode::Char('v' | 'V')) if plain => {
                self.selects = Span::begun_by(key);
                self.selects.map(Does::Select).into_iter().collect()
            }
            (_, KeyCode::Char(':')) if plain => {
                self.commands(None);
                vec![]
            }
            (_, KeyCode::Char(sought @ ('/' | '?' | 'n' | 'N' | '*' | '#'))) if plain => {
                self.seeks(sought, count)
            }
            _ if scrolls.is_some() => scrolls.map(Does::Scroll).into_iter().collect(),
            // Escape cancels a waiting key and closes nothing, ever.
            (_, KeyCode::Esc) => vec![],
            (_, KeyCode::Char('q')) if plain => {
                self.note = Some(parts(&["q does nothing", ":q closes"]));
                vec![]
            }
            _ => self.changing(first, key, count, now).unwrap_or_else(|| {
                self.note = Some(not_here(&named(key)));
                vec![]
            }),
        }
    }
}

impl Modes {
    /// A key on the search line: it types into the pattern, which is
    /// sought anew at each key as his editor's `incsearch` seeks it,
    /// keeps it at Return, or gives the search up.
    fn search(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        if let Some(does) = self.sought_before(key) {
            // A pattern written whole has the caret at its end.
            self.caret.ends();
            return does;
        }
        let Mode::Search { typed, back } = &mut self.mode else {
            return vec![];
        };
        let back = *back;
        let control = key.modifiers == KeyModifiers::CONTROL;
        let cancels = key.code == KeyCode::Esc || (control && key.code == KeyCode::Char('c'));
        match key.code {
            KeyCode::Enter => {
                let said = std::mem::take(typed);
                self.mode = Mode::Normal;
                // Held, it would give the cell the keys.
                self.asked = Some((KeyCode::Enter, now, Pressed::Once));
                return vec![Does::Seek(Seek::Keeps { said, back })];
            }
            // Backspace on an empty line gives the search up, as Vim's
            // does.
            _ if cancels || (caret::leaves(key) && typed.is_empty()) => {
                self.mode = Mode::Normal;
                return vec![Does::Seek(Seek::Drops)];
            }
            // A key that moves in the pattern seeks nothing anew, and
            // one that's none of the line's does nothing.
            _ => {
                if self.caret.edits(typed, key) != Some(true) {
                    return vec![];
                }
            }
        }
        let said = typed.clone();
        vec![Does::Seek(Seek::Tries { said, back })]
    }
}

impl Modes {
    /// A key in the finder: it types into what's sought, moves the
    /// choice, opens the cell chosen, or stops the typing.
    fn find(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        // A note is said until the next key, here as over the list:
        // Return on a row with nothing to open says so and stays.
        self.note = None;
        let Mode::Find(typed) = &mut self.mode else {
            return vec![];
        };
        let control = key.modifiers == KeyModifiers::CONTROL;
        let shift = key.modifiers == KeyModifiers::SHIFT;
        let typing = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        match key.code {
            // The keys that page the preview of his editor's finder
            // page the chosen row's side, here as over the list.
            KeyCode::Down if shift => return vec![Does::Side(1)],
            KeyCode::Up if shift => return vec![Does::Side(-1)],
            // Escape stops the typing, as it does in his editor, and
            // the list is then his to move through; Ctrl+C leaves a
            // line as Escape does. Neither closes the finder.
            KeyCode::Esc => self.mode = Mode::Listed(std::mem::take(typed)),
            KeyCode::Char('c') if control => self.mode = Mode::Listed(std::mem::take(typed)),
            KeyCode::Enter => {
                self.asked = Some((KeyCode::Enter, now, Pressed::Once));
                return vec![Does::Open];
            }
            KeyCode::Down => return vec![Does::Choose(Step::By(1))],
            KeyCode::Up => return vec![Does::Choose(Step::By(-1))],
            KeyCode::Char('n' | 'j') if control => return vec![Does::Choose(Step::By(1))],
            KeyCode::Char('p' | 'k') if control => return vec![Does::Choose(Step::By(-1))],
            KeyCode::Char('u') if control => {
                typed.clear();
                return vec![Does::Choose(Step::First)];
            }
            KeyCode::Char('w') if control => {
                word_back(typed);
                return vec![Does::Choose(Step::First)];
            }
            code if code == KeyCode::Backspace || (control && code == KeyCode::Char('h')) => {
                typed.pop();
                return vec![Does::Choose(Step::First)];
            }
            KeyCode::Char(letter) if typing => {
                typed.push(letter);
                return vec![Does::Choose(Step::First)];
            }
            _ => {}
        }
        vec![]
    }

    /// The finder's list once the typing has stopped: the keys his
    /// editor moves a cursor by move the choice, each after a count
    /// where one is typed, and the keys that begin typing there go
    /// back to the prompt. Every row answers what was typed, so `n`
    /// and `N` go to the next and the one before, round the ends.
    /// `yy` and `Y` copy the chosen row, or a count of them, and
    /// `y` or `Y` the rows selected. `dd`, and `d` over them, have
    /// the window ask whether to close the cells among them. Escape
    /// closes nothing here either: `:q` and `Z Z` close the finder,
    /// as they close a window of his editor's.
    fn listed(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        self.note = None;
        let count = self.count.take();
        let first = self.pair.take().map(|(first, _)| first);
        let control = key.modifiers == KeyModifiers::CONTROL;
        let shift = key.modifiers == KeyModifiers::SHIFT;
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let times = i32::try_from(count.unwrap_or(1)).unwrap_or(i32::MAX);
        // A count before `G` or `gg` names a row, as it names a line;
        // one before a key that goes half a page goes that many rows,
        // and one before a key that goes a page that many pages.
        let row = |end: i32| count.map_or(Step::By(end), Step::Row);
        let half = |on: i32| count.map_or(Step::Pages(on), |_| Step::By(times.saturating_mul(on)));
        let pages = |on: i32| Step::Pages(times.saturating_mul(2).saturating_mul(on));
        // His editor's key for the buffer he was in before leaves a
        // list for it, and after a count for the buffer of that
        // number: the window opens it, or says why not and the list
        // stays.
        if first.is_none()
            && let Some(does) = self.between(None, key, count, now)
        {
            return vec![does];
        }
        let step = match (first, key.code) {
            // Escape lets a waiting key go and no more, or else
            // cancels a count and steps back out of a selection of
            // rows, as his editor's does over either, and closes
            // nothing, ever.
            (waiting, KeyCode::Esc) => {
                if waiting.is_none() {
                    self.rows = false;
                }
                return vec![];
            }
            (Some('y'), KeyCode::Char('y')) if plain => return self.copies(now, count),
            (Some('d'), KeyCode::Char('d')) if plain => return self.ends(count),
            (Some('g'), KeyCode::Char('g')) if plain => row(i32::MIN),
            // The rows last selected, selected again: the window
            // holds which, and says so where none were. Over rows
            // selected the pair is no key here.
            (Some('g'), KeyCode::Char('v')) if plain && !self.rows => {
                self.rows = true;
                return vec![Does::Repick];
            }
            (Some('Z'), KeyCode::Char('Z')) if plain => {
                // Held, it would go on to close the window, which the
                // same pair closes once no finder floats.
                self.asked = Some((KeyCode::Char('Z'), now, Pressed::Once));
                return self.unlisted(Mode::Normal);
            }
            (Some(pair), _) => {
                self.note = Some(not_here(&format!("{pair} {}", named(key))));
                return vec![];
            }
            // Over rows selected `y` copies them at once, as it
            // copies a selection of his editor's, `Y` the same, a
            // row being whole already, and Ctrl+C does as it does
            // over a selection anywhere. With none selected `Y` is
            // `y y`: a row has no letters for it to stop short of.
            (_, KeyCode::Char('y' | 'Y')) if plain && self.rows => return self.copies(now, None),
            (_, KeyCode::Char('Y')) if plain => return self.copies(now, count),
            (_, KeyCode::Char('c')) if control && self.rows => return self.copies(now, None),
            (_, KeyCode::Char('d')) if plain && self.rows => return self.ends(None),
            // As many changes taken back as were counted, one where
            // none was, and a selection of rows left standing.
            (_, KeyCode::Char('u')) if plain => return vec![Does::Undo(count.unwrap_or(1))],
            // The last close asked again from the chosen row, a
            // count before it in place of the rows that one took.
            // Over rows selected it is no key, as in his editor.
            (_, KeyCode::Char('.')) if plain && !self.rows => return vec![Does::Again(count)],
            // A row has no letters to choose among, so `v` is `V`:
            // either begins selecting at the chosen row, and either
            // ends it.
            (_, KeyCode::Char('v' | 'V')) if plain => {
                self.rows = !self.rows;
                return if self.rows { vec![Does::Pick] } else { vec![] };
            }
            (_, KeyCode::Char(pair @ ('g' | 'Z' | 'y' | 'd'))) if plain => {
                // A count waits with `g`, `y` or `d` for the pair's
                // second key, and goes with `Z`, which takes none.
                self.pair = Some((pair, now));
                self.count = count.filter(|_| pair != 'Z');
                return vec![];
            }
            (_, KeyCode::Char('G')) if plain => row(i32::MAX),
            (_, KeyCode::Char(figure @ '0'..='9'))
                if plain && (figure != '0' || count.is_some()) =>
            {
                self.counts_on(figure, count);
                return vec![];
            }
            // A page of the chosen row's side, or a count of them,
            // by the keys his editor's finder pages its preview by.
            (_, KeyCode::Down) if shift => return vec![Does::Side(times)],
            (_, KeyCode::Up) if shift => return vec![Does::Side(-times)],
            (_, KeyCode::Down) => Step::By(times),
            (_, KeyCode::Up) => Step::By(-times),
            (_, KeyCode::Char('j')) if plain => Step::By(times),
            (_, KeyCode::Char('k')) if plain => Step::By(-times),
            (_, KeyCode::Char('n' | 'j')) if control => Step::By(times),
            (_, KeyCode::Char('p' | 'k')) if control => Step::By(-times),
            (_, KeyCode::Char('n')) if plain => Step::Round(times),
            (_, KeyCode::Char('N')) if plain => Step::Round(-times),
            (_, KeyCode::Char('d')) if control => half(1),
            (_, KeyCode::Char('u')) if control => half(-1),
            (_, KeyCode::Char('f')) if control => pages(1),
            (_, KeyCode::Char('b')) if control => pages(-1),
            (_, KeyCode::PageDown) => pages(1),
            (_, KeyCode::PageUp) => pages(-1),
            (_, KeyCode::Char(typing @ ('i' | 'a' | 'I' | 'A' | '/' | '?' | ':'))) if plain => {
                return self.typed_from_the_list(typing);
            }
            (_, KeyCode::Char('-')) if plain => {
                // Out a level, as in his file buffer. The window says
                // what's typed over the list he comes out to, since
                // it knows whether there's one further out at all.
                self.rows = false;
                return vec![Does::Out];
            }
            (_, KeyCode::Enter) => {
                self.asked = Some((KeyCode::Enter, now, Pressed::Once));
                self.rows = false;
                return vec![Does::Open];
            }
            _ => {
                self.note = Some(not_here(&named(key)));
                return vec![];
            }
        };
        vec![Does::Choose(step)]
    }

    /// The finder lists something else, a level out or a level in,
    /// with `typed` over it. The keys stay whose they were: the
    /// prompt's where Return was typed at it, so a name typed on
    /// narrows the list gone into, and the list's otherwise.
    pub fn relisted(&mut self, typed: String) {
        self.rows = false;
        self.mode = match self.mode {
            Mode::Find(_) => Mode::Find(typed),
            _ => Mode::Listed(typed),
        };
    }

    /// A key that begins typing from the finder's list. `i`, `a` and
    /// their capitals go on with what was typed, as they go on with a
    /// line; `/` and `?` begin the find afresh, as they begin a
    /// search; and `:` opens the command line over the list, which
    /// stays as it is beneath it.
    fn typed_from_the_list(&mut self, key: char) -> Vec<Does> {
        let Mode::Listed(typed) = &mut self.mode else {
            return vec![];
        };
        let typed = std::mem::take(typed);
        self.rows = false;
        match key {
            ':' => {
                self.commands(Some(typed));
                vec![]
            }
            '/' | '?' => {
                self.mode = Mode::Find(String::new());
                vec![Does::Choose(Step::First)]
            }
            _ => self.unlisted(Mode::Find(typed)),
        }
    }

    /// Leaves the finder's list for another mode, asking nothing of
    /// the window. A selection of its rows is the list's, and gone
    /// once the keys go anywhere else.
    fn unlisted(&mut self, mode: Mode) -> Vec<Does> {
        self.mode = mode;
        self.rows = false;
        vec![]
    }
}

/// How far into what's typed its last word begins, the spaces after
/// it its own: what Ctrl+W erases back to, as in his shell.
fn word_start(typed: &str) -> usize {
    typed.trim_end().rfind(' ').map_or(0, |space| space + 1)
}

/// Takes the last word off what's typed.
fn word_back(typed: &mut String) {
    typed.truncate(word_start(typed));
}

/// What a letter that moves Normal's cursor does: its motion, as many
/// times as the count before it says or once. But `%`, which a count
/// makes another key, as it is in Vim: to that percent of the way
/// down the screen's lines, where alone it's to a bracket's other end.
fn moves(letter: char, count: Option<u32>) -> Does {
    match (letter, count) {
        ('%', Some(percent)) => Does::Scroll(Move::Percent(percent)),
        _ => Does::Go(Motion::of(letter), count.unwrap_or(1)),
    }
}

/// What a key that moves Normal's cursor does after its count, and
/// nothing where it's no such key: a letter's motion, and an arrow's
/// or a key's beside the arrows as its letter's. His editor's
/// Ctrl+End is its `G` and then its `$`: the last line, or a count's,
/// and that line's last letter.
fn moved(key: &KeyEvent, count: Option<u32>) -> Vec<Does> {
    if key.code == KeyCode::End && controlled(key) {
        let last = count.map_or(Move::Bottom, Move::Line);
        return vec![Does::Scroll(last), moves('$', None)];
    }
    let moved = moving(key).map(|letter| moves(letter, count));
    moved.into_iter().collect()
}

/// What one of five keys does after `g`: at `*` or `#` the word
/// under the cursor is sought wherever it is, on or back, and at `e`
/// or `E` the cursor goes back to the end of the word before, by
/// Vim's small word or its big one; each as many times as counted.
/// At `a` the letter under the cursor is said, whatever was counted.
fn after_g(key: char, count: Option<u32>) -> Vec<Does> {
    let times = count.unwrap_or(1);
    vec![match key {
        'a' => Does::Numbers,
        'e' => Does::Go(Motion::WordEndBack, times),
        'E' => Does::Go(Motion::BigWordEndBack, times),
        way => Does::Seek(Seek::Part {
            back: way == '#',
            times,
        }),
    }]
}

/// What a key that puts a line at a row of the view does: the line
/// the cursor is on, or after a count the line of that number, which
/// the cursor goes to first, as Vim's does, past the last the last.
fn placed(at: Option<Put>, count: Option<u32>) -> Vec<Does> {
    let line = count.map(Move::Line);
    (line.into_iter().chain(at.map(Move::Put)))
        .map(Does::Scroll)
        .collect()
}

/// Whether `key` is pressed with Control held and nothing else.
fn controlled(key: &KeyEvent) -> bool {
    key.modifiers == KeyModifiers::CONTROL
}

/// Where a key that moves normal's view moves it, as Vim's own do,
/// or takes the cursor to in the view as it stands: to a row a count
/// names from its first or its last. A count before `G` names a line
/// of the screen's, as one before `g g` does, and one before Ctrl+E
/// or Ctrl+Y is that many lines. One before Ctrl+F or Ctrl+B is
/// that many screens, and one before Ctrl+D or Ctrl+U the lines half
/// a screen is, then and after.
fn scrolls(key: &KeyEvent, count: Option<u32>) -> Option<Move> {
    let lines = i32::try_from(count.unwrap_or(1)).unwrap_or(i32::MAX);
    let control = key.modifiers == KeyModifiers::CONTROL;
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    match key.code {
        KeyCode::Char('G') if plain => Some(count.map_or(Move::Bottom, Move::Line)),
        KeyCode::Char('e') if control => Some(Move::Lines(-lines)),
        KeyCode::Char('y') if control => Some(Move::Lines(lines)),
        KeyCode::Char('d') if control => Some(count.map_or(HALF_ON, |_| Move::Along(-lines))),
        KeyCode::Char('u') if control => Some(count.map_or(HALF_BACK, |_| Move::Along(lines))),
        KeyCode::Char('f') if control => Some(Move::Screens(-lines)),
        KeyCode::Char('b') if control => Some(Move::Screens(lines)),
        KeyCode::PageDown => Some(Move::Screens(-lines)),
        KeyCode::PageUp => Some(Move::Screens(lines)),
        // His editor's Ctrl+Home is its `g g`.
        KeyCode::Home if control => Some(Move::first(count)),
        KeyCode::Char(row) if plain => Put::of(row).map(|row| Move::Onto(row, count.unwrap_or(1))),
        _ => None,
    }
}

/// Half a screen on, and back, where no count says how many lines.
const HALF_ON: Move = Move::Half { back: false };
const HALF_BACK: Move = Move::Half { back: true };

/// A key by the name a note says it in, which is the name the key
/// map spells it by: what's held with it, then the key. A letter
/// says its own Shift, and a terminal says Shift+Tab as one key. A
/// note said "that key" of every key but a letter, alone or with
/// Ctrl (his journal of 2026-12-11 holds it ten times), which told
/// nobody what he had pressed; it says so now only of a key no key
/// map spells.
pub(crate) fn named(key: &KeyEvent) -> String {
    let name = match key.code {
        KeyCode::Char(' ') => "Space".to_owned(),
        KeyCode::Char(letter) => letter.to_string(),
        KeyCode::F(number) => format!("F{number}"),
        code => match spelled(code) {
            Some(name) => name.to_owned(),
            None => return "that key".to_owned(),
        },
    };
    let letter = matches!(key.code, KeyCode::Char(_));
    let shifted = key.code == KeyCode::BackTab || key.modifiers.contains(KeyModifiers::SHIFT);
    let held = [
        (key.modifiers.contains(KeyModifiers::CONTROL), "Ctrl+"),
        (key.modifiers.contains(KeyModifiers::ALT), "Alt+"),
        (key.modifiers.contains(KeyModifiers::SUPER), "Super+"),
        (shifted && !letter, "Shift+"),
    ];
    let held: String = held
        .iter()
        .filter_map(|(is, word)| is.then_some(*word))
        .collect();
    format!("{held}{name}")
}

/// A key that types no letter, by the name the key map spells.
fn spelled(code: KeyCode) -> Option<&'static str> {
    Some(match code {
        KeyCode::Enter => "Return",
        KeyCode::Esc => "Escape",
        KeyCode::Backspace => "Backspace",
        KeyCode::Tab | KeyCode::BackTab => "Tab",
        KeyCode::Delete => "Delete",
        KeyCode::Insert => "Insert",
        KeyCode::Home => "Home",
        KeyCode::End => "End",
        KeyCode::PageUp => "Page_Up",
        KeyCode::PageDown => "Page_Down",
        KeyCode::Up => "Up",
        KeyCode::Down => "Down",
        KeyCode::Left => "Left",
        KeyCode::Right => "Right",
        _ => return None,
    })
}

fn parts(words: &[&str]) -> Vec<String> {
    words.iter().map(|part| (*part).to_owned()).collect()
}

/// What a key with no meaning where it was pressed says: that it
/// isn't here, by its name, and nothing after it. His editor names
/// no other key to press for one it doesn't take, and the two this
/// named were the same whatever he had meant.
fn not_here(key: &str) -> Vec<String> {
    vec![format!("{key} not here")]
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use super::*;
    use crate::pressed::{ALT, CONTROL, NONE, SHIFT, key, pressed};

    pub(super) fn letter(letter: char) -> Event {
        let modifiers = if letter.is_uppercase() { SHIFT } else { NONE };
        key(KeyCode::Char(letter), modifiers)
    }

    pub(super) fn noted(modes: &Modes) -> Vec<&str> {
        modes.note.iter().flatten().map(String::as_str).collect()
    }

    /// What's typed on the line a prompt or a command holds.
    pub(super) fn line(modes: &Modes) -> &str {
        match &modes.mode {
            Mode::Command(typed) => typed,
            other => panic!("the line is gone: {other:?}"),
        }
    }

    pub(super) fn normal() -> Modes {
        let mut modes = Modes::default();
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(modes.mode, Mode::Normal);
        modes
    }

    #[test]
    fn at_rest_every_key_is_the_cell_s_and_shift_escape_is_its_escape() {
        let mut modes = Modes::default();
        let did = pressed(
            &mut modes,
            &[letter('q'), key(KeyCode::Esc, SHIFT), letter(':')],
        );
        assert_eq!(
            did,
            [
                Does::Send(b"q".to_vec()),
                Does::Send(vec![0x1b]),
                Does::Send(b":".to_vec())
            ]
        );
        assert_eq!(modes.mode, Mode::Cell);
        // A cell that hears keys let go hears this one pressed and
        // let go, as Escape alone.
        let now = Instant::now();
        let held = [key(KeyCode::Esc, SHIFT), released(KeyCode::Esc, SHIFT)];
        let did: Vec<Does> = (held.iter())
            .flat_map(|key| modes.take(key, pi(), now))
            .collect();
        let sent = [&b"\x1b[27u"[..], b"\x1b[27;1:3u"].map(|sent| Does::Send(sent.to_vec()));
        assert_eq!(did, sent);
    }

    #[test]
    fn escape_stops_the_typing_and_sends_the_cell_nothing() {
        let mut modes = Modes::default();
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn shift_escape_in_normal_sends_the_cell_escape_and_the_keys_stay_the_window_s() {
        let mut modes = normal();
        let now = Instant::now();
        let held = [key(KeyCode::Esc, SHIFT), released(KeyCode::Esc, SHIFT)];
        let did: Vec<Does> = (held.iter())
            .flat_map(|key| modes.take(key, pi(), now))
            .collect();
        let sent = [&b"\x1b[27u"[..], b"\x1b[27;1:3u"].map(|sent| Does::Send(sent.to_vec()));
        assert_eq!(did, sent, "pressed and let go, as Escape alone");
        assert_eq!(modes.mode, Mode::Normal);
        // Escape there is Normal's own, and the cell hears nothing.
        assert_eq!(modes.take(&key(KeyCode::Esc, NONE), pi(), now), []);
        // Let go, it takes no words the line has come to say since;
        // pressed, it takes them.
        modes.stand(&["said since"]);
        let _ = modes.take(&released(KeyCode::Esc, SHIFT), pi(), now);
        assert!(modes.note.is_some(), "its release took the line's words");
        let _ = modes.take(&key(KeyCode::Esc, SHIFT), pi(), now);
        assert!(modes.note.is_none(), "pressed, it left the line's words");
        // A key half given ends at it as at Escape: the leader's n
        // after it is no leader's.
        let led = [letter(' '), key(KeyCode::Esc, SHIFT), letter('n')];
        let did = pressed(&mut modes, &led);
        assert!(did.contains(&Does::Send(vec![0x1b])), "{did:?}");
        assert!(!did.contains(&Does::Next), "the leader waited past it");
    }

    #[test]
    fn a_window_opens_in_normal_and_i_a_or_return_gives_its_cell_the_keys() {
        for tells in [true, false] {
            for gives in [letter('i'), letter('a'), key(KeyCode::Enter, NONE)] {
                let mut modes = Modes::telling(tells);
                assert_eq!(
                    modes.mode,
                    Mode::Normal,
                    "it opened with the keys the cell's"
                );
                // What he types as it opens is Normal's, and no cell's.
                let did = pressed(&mut modes, &[letter('l'), letter('x')]);
                let sent = did.iter().any(|does| matches!(does, Does::Send(_)));
                assert!(!sent, "the cell was typed to before he asked: {did:?}");
                assert_eq!(modes.mode, Mode::Normal);
                // The cell hears what he types once he asks, from the
                // key after the one that asked.
                assert_eq!(pressed(&mut modes, &[gives]), [Does::Scroll(Move::Bottom)]);
                assert_eq!(modes.mode, Mode::Cell);
                let did = pressed(&mut modes, &[letter('x')]);
                assert_eq!(did, [Does::Send(b"x".to_vec())]);
            }
        }
    }

    #[test]
    fn a_terminal_that_can_t_tell_the_two_apart_leaves_escape_the_cell_s() {
        let mut modes = Modes::telling(false);
        let _ = pressed(&mut modes, &[letter('i')]);
        let did = pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(did, [Does::Send(vec![0x1b])]);
        assert_eq!(modes.mode, Mode::Cell);
        // A Shift+Escape that arrives all the same takes the keys, as
        // it did, and in Normal is sent to no cell.
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, SHIFT)]), []);
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, SHIFT)]), []);
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn vim_s_two_keys_stop_the_typing_where_shift_escape_can_t_be_told() {
        let mut modes = Modes::default();
        let did = pressed(
            &mut modes,
            &[
                key(KeyCode::Char('4'), CONTROL),
                key(KeyCode::Char('n'), CONTROL),
            ],
        );
        assert_eq!(did, []);
        assert_eq!(modes.mode, Mode::Normal);
    }

    /// The modes pi asks its terminal for, a key's release among them.
    pub(super) fn pi() -> TermMode {
        TermMode::DISAMBIGUATE_ESC_CODES | TermMode::REPORT_EVENT_TYPES
    }

    fn released(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new_with_kind(
            code,
            modifiers,
            KeyEventKind::Release,
        ))
    }

    #[test]
    fn a_cell_that_hears_releases_hears_none_of_a_key_it_never_heard_pressed() {
        let mut modes = Modes::default();
        let now = Instant::now();
        let leaving = [
            key(KeyCode::Char('\\'), CONTROL),
            released(KeyCode::Char('\\'), CONTROL),
            key(KeyCode::Char('n'), CONTROL),
        ];
        let did: Vec<Does> = leaving
            .iter()
            .flat_map(|key| modes.take(key, pi(), now))
            .collect();
        assert_eq!(did, [], "the way out of the cell sent the cell something");
        assert_eq!(modes.mode, Mode::Normal);
    }

    /// The cell's keys with a note on the line that a frame first
    /// drew `ago`, as one said of work that came back while he typed
    /// to a session, and the moment that is now.
    fn read_for(note: &str, ago: Duration) -> (Modes, Instant) {
        let mut modes = Modes {
            note: Some(vec![note.to_owned()]),
            ..Modes::default()
        };
        let first = Instant::now();
        modes.drawn(first);
        (modes, first + ago)
    }

    #[test]
    fn a_key_typed_into_the_cell_takes_a_note_that_has_stood_long_enough_to_read() {
        let (mut modes, now) = read_for("Gate on a Room ended", READ);
        let did = modes.take(&letter('a'), TermMode::empty(), now);
        assert_eq!(did, [Does::Send(b"a".to_vec())]);
        assert_eq!(noted(&modes), [""; 0], "the note stood past a key typed on");
        assert_eq!(modes.mode, Mode::Cell, "the keys left the cell");
    }

    #[test]
    fn ctrl_z_is_sent_to_no_cell_and_the_line_says_why() {
        let ctrl_z = |kind| {
            let (code, held) = (KeyCode::Char('z'), KeyModifiers::CONTROL);
            Event::Key(KeyEvent::new_with_kind(code, held, kind))
        };
        let now = Instant::now();
        // Pressed, held on or let go, to a cell that asked its
        // terminal for nothing and to pi alike, which hears each
        // as an escape of its own: nothing is sent, the keys stay
        // the cell's and only the press says why.
        for cell in [TermMode::empty(), pi()] {
            let mut modes = Modes::default();
            let did = modes.take(&ctrl_z(KeyEventKind::Press), cell, now);
            assert_eq!(did, [], "pressed: {cell:?}");
            let why = "it would stop the session, and nothing here wakes one";
            assert_eq!(noted(&modes), ["Ctrl+Z not sent", why]);
            modes.note = None;
            for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
                let did = modes.take(&ctrl_z(kind), cell, now);
                assert_eq!(did, [], "{kind:?}: {cell:?}");
            }
            assert_eq!(noted(&modes), [""; 0], "said when held on or let go");
            assert_eq!(modes.mode, Mode::Cell, "the keys left the cell");
        }
        // What was held to leave the cell by, and wasn't ended, is
        // the cell's still, and the Ctrl+Z after it isn't.
        let mut modes = Modes::default();
        let begun = key(KeyCode::Char('\\'), KeyModifiers::CONTROL);
        assert_eq!(modes.take(&begun, TermMode::empty(), now), []);
        let did = modes.take(&ctrl_z(KeyEventKind::Press), TermMode::empty(), now);
        assert_eq!(did, [Does::Send(vec![0x1c])], "the key held before it");
        // No other key held with Ctrl is it, nor z with anything
        // else, and none says what it says.
        let mut modes = Modes::default();
        let both = KeyModifiers::CONTROL | KeyModifiers::ALT;
        for other in [
            key(KeyCode::Char('y'), KeyModifiers::CONTROL),
            key(KeyCode::Char('z'), both),
            letter('z'),
        ] {
            let did = modes.take(&other, TermMode::empty(), now);
            assert!(matches!(did[..], [Does::Send(_)]), "{other:?}: {did:?}");
            assert_eq!(noted(&modes), [""; 0], "{other:?} said something");
        }
    }

    #[test]
    fn ctrl_v_typed_into_the_cell_is_said_apart_with_what_it_sends_and_how_it_was_pressed() {
        let ctrl_v = |kind| {
            let (code, held) = (KeyCode::Char('v'), KeyModifiers::CONTROL);
            Event::Key(KeyEvent::new_with_kind(code, held, kind))
        };
        let now = Instant::now();
        let mut modes = Modes::default();
        // A cell that asked its terminal for nothing hears one byte,
        // and nothing of a key let go.
        let did = modes.take(&ctrl_v(KeyEventKind::Press), TermMode::empty(), now);
        let (sent, pressed) = (vec![0x16], true);
        assert_eq!(did, [Does::Pastes { sent, pressed }]);
        let did = modes.take(&ctrl_v(KeyEventKind::Repeat), TermMode::empty(), now);
        let (sent, pressed) = (vec![0x16], false);
        assert_eq!(did, [Does::Pastes { sent, pressed }], "held on");
        let did = modes.take(&ctrl_v(KeyEventKind::Release), TermMode::empty(), now);
        assert_eq!(did, [], "let go");
        // pi hears each as its own escape, the letting go too.
        for (kind, said, pressed) in [
            (KeyEventKind::Press, &b"\x1b[118;5u"[..], true),
            (KeyEventKind::Release, b"\x1b[118;5:3u", false),
        ] {
            let did = modes.take(&ctrl_v(kind), pi(), now);
            let sent = said.to_vec();
            assert_eq!(did, [Does::Pastes { sent, pressed }], "{kind:?}");
        }
        // No other key held with Ctrl is one, nor v with anything else.
        let other = key(KeyCode::Char('b'), KeyModifiers::CONTROL);
        let did = modes.take(&other, TermMode::empty(), now);
        assert_eq!(did, [Does::Send(vec![0x02])]);
        let both = key(
            KeyCode::Char('v'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        );
        let did = modes.take(&both, TermMode::empty(), now);
        assert!(matches!(did[..], [Does::Send(_)]), "with Alt: {did:?}");
        let did = modes.take(&letter('v'), TermMode::empty(), now);
        assert_eq!(did, [Does::Send(b"v".to_vec())]);
        assert_eq!(modes.mode, Mode::Cell, "the keys left the cell");
    }

    #[test]
    fn a_key_typed_sooner_than_a_note_can_be_read_leaves_it() {
        let (mut modes, now) = read_for("Gate on a Room ended", Duration::from_secs(1));
        let did = modes.take(&letter('a'), TermMode::empty(), now);
        assert_eq!(did, [Does::Send(b"a".to_vec())]);
        assert_eq!(noted(&modes), ["Gate on a Room ended"]);
        // Drawn again as it stands, it is read from its first frame.
        modes.drawn(now);
        let did = modes.take(
            &letter('b'),
            TermMode::empty(),
            now + Duration::from_secs(2),
        );
        assert_eq!(did, [Does::Send(b"b".to_vec())]);
        assert_eq!(
            noted(&modes),
            [""; 0],
            "a frame drawn anew began its wait again"
        );
    }

    #[test]
    fn a_note_no_frame_has_drawn_stands_and_one_said_after_another_is_read_from_its_own() {
        // No frame has shown it: he can't have read it, however long
        // ago the note before it was drawn.
        let (mut modes, now) = read_for("Gate on a Room ended", Duration::from_secs(2));
        modes.note = Some(vec!["The Mirror Builds is here".to_owned()]);
        let later = now + Duration::from_secs(60);
        modes.take(&letter('a'), TermMode::empty(), later);
        assert_eq!(noted(&modes), ["The Mirror Builds is here"]);
        // First drawn two seconds after the first, it stands at that
        // one's three seconds, and goes at its own.
        modes.drawn(now);
        modes.take(
            &letter('b'),
            TermMode::empty(),
            now + Duration::from_secs(1),
        );
        assert_eq!(noted(&modes), ["The Mirror Builds is here"]);
        modes.take(&letter('c'), TermMode::empty(), now + READ);
        assert_eq!(
            noted(&modes),
            [""; 0],
            "it stood past its own three seconds"
        );
    }

    #[test]
    fn a_key_let_go_under_a_note_is_sent_and_the_note_stands() {
        // The key was pressed before the note was said: he has read
        // nothing yet, and its release is no key of his typed on.
        let (mut modes, now) = read_for("Gate on a Room ended", READ);
        let did = modes.take(&released(KeyCode::Char('a'), NONE), pi(), now);
        assert_eq!(did.len(), 1, "the cell wasn't told its key was let go");
        assert_eq!(noted(&modes), ["Gate on a Room ended"]);
    }

    #[test]
    fn a_key_the_cell_is_sent_nothing_of_leaves_the_note_standing() {
        // Ctrl+\ is held until the key after it says whose it is.
        let (mut modes, now) = read_for("Gate on a Room ended", READ);
        let did = modes.take(&key(KeyCode::Char('\\'), CONTROL), TermMode::empty(), now);
        assert_eq!(did, [], "the first key of the way out was sent");
        assert_eq!(noted(&modes), ["Gate on a Room ended"]);
        // A letter after it sends both to the cell, and he has typed on.
        let did = modes.take(&letter('x'), TermMode::empty(), now);
        assert_eq!(
            did.len(),
            2,
            "the held key and the letter weren't both sent"
        );
        assert_eq!(noted(&modes), [""; 0], "the note stood past keys typed on");
    }

    #[test]
    fn the_key_that_gives_the_keys_back_is_never_said_let_go_to_the_cell() {
        for back in [KeyCode::Char('i'), KeyCode::Char('a'), KeyCode::Enter] {
            let mut modes = normal();
            let now = Instant::now();
            let typed = [
                key(back, NONE),
                released(back, NONE),
                letter('x'),
                released(KeyCode::Char('x'), NONE),
            ];
            let did: Vec<Does> = typed
                .iter()
                .flat_map(|key| modes.take(key, pi(), now))
                .collect();
            let sequence = |rest: &str| Does::Send([&[0x1b, b'['], rest.as_bytes()].concat());
            assert_eq!(
                did,
                [
                    Does::Scroll(Move::Bottom),
                    Does::Send(b"x".to_vec()),
                    sequence("120;1:3u")
                ],
                "{back:?} gave the keys back and was then said to the cell"
            );
        }
    }

    #[test]
    fn the_key_that_gave_the_keys_back_repeats_into_nothing_and_types_once_pressed_anew() {
        for back in [KeyCode::Char('i'), KeyCode::Enter] {
            let mut modes = normal();
            let now = Instant::now();
            let anew = now + HELD + Duration::from_millis(1);
            let held = Event::Key(KeyEvent::new_with_kind(back, NONE, KeyEventKind::Repeat));
            let typed = [
                (key(back, NONE), now),
                (held.clone(), now),
                (held, now),
                (key(back, NONE), anew),
                (released(back, NONE), anew),
            ];
            // As the window takes them: a Return still held is nobody's.
            let did: Vec<Does> = typed
                .iter()
                .flat_map(|(key, at)| {
                    if modes.still_held(key, *at) {
                        Vec::new()
                    } else {
                        modes.take(key, pi(), *at)
                    }
                })
                .collect();
            assert_eq!(
                did.first(),
                Some(&Does::Scroll(Move::Bottom)),
                "{back:?} didn't give the keys back"
            );
            // Return's release is never said to a cell that didn't ask
            // for every key as a sequence, so only the letter's follows.
            let (typed, let_go): (&[u8], &[u8]) = match back {
                KeyCode::Enter => (b"\r", b""),
                _ => (b"i", b"\x1b[105;1:3u"),
            };
            let sent: Vec<u8> = did[1..]
                .iter()
                .flat_map(|did| match did {
                    Does::Send(bytes) => bytes.clone(),
                    _ => Vec::new(),
                })
                .collect();
            assert_eq!(
                sent,
                [typed, let_go].concat(),
                "{back:?} held was typed into the cell, or pressed anew wasn't"
            );
        }
    }

    #[test]
    fn the_leader_waits_for_its_verb_and_names_each_once_it_has_waited() {
        let mut modes = normal();
        let now = Instant::now();
        assert_eq!(modes.take(&letter(' '), pi(), now), []);
        // Nothing is named at once: a verb pressed straight after the
        // leader is done before anything could be read.
        assert_eq!((modes.note.as_ref(), modes.lists()), (None, false));
        assert_eq!(modes.wakes(), Some(now + language::which_key()));
        // Held, the leader waits from its first press.
        let held = now + language::which_key() / 2;
        assert_eq!(modes.take(&letter(' '), pi(), held), []);
        assert_eq!(modes.wakes(), Some(now + language::which_key()));
        let short = language::which_key()
            .checked_sub(Duration::from_millis(1))
            .expect("the language's wait is no shorter than a millisecond");
        modes.woke(now + short);
        assert!(!modes.lists(), "the verbs were named before their wait");
        modes.woke(now + language::which_key());
        assert!(modes.lists(), "the verbs weren't named after their wait");
        assert_eq!(modes.wakes(), None, "it asked to be woken once named");
        // Named, they stay so while the leader is held or pressed again.
        assert_eq!(modes.take(&letter(' '), pi(), held), []);
        assert!(modes.lists(), "the leader pressed again unnamed its verbs");
        // Long past a pair's wait, the leader still takes its verb,
        // which ends the naming.
        let later = now + Duration::from_secs(60);
        assert_eq!(
            modes.take(&letter('f'), pi(), later),
            [Does::Choose(Step::First)]
        );
        assert_eq!(modes.mode, Mode::Find(String::new()));
        assert_eq!(
            (modes.note.as_ref(), modes.lists()),
            (None, false),
            "the verbs are still named under the finder"
        );
        // Escape cancels the leader, named or not, and a time that
        // comes with no leader waiting names nothing.
        let mut modes = normal();
        assert_eq!(modes.take(&letter(' '), pi(), now), []);
        modes.woke(now + language::which_key());
        assert_eq!(modes.take(&key(KeyCode::Esc, NONE), pi(), later), []);
        assert_eq!((modes.lists(), modes.wakes()), (false, None));
        modes.woke(later);
        assert!(!modes.lists(), "the verbs were named with no leader");
    }

    /// Modes whose leader took its verb at `now`, and what that did.
    fn led(verb: char, now: Instant) -> (Modes, Vec<Does>) {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' ')]);
        let did = modes.take(&letter(verb), pi(), now);
        (modes, did)
    }

    #[test]
    fn the_leader_s_b_and_n_ask_for_a_cell_and_held_are_nobody_s_as_return_is() {
        for (verb, does) in [('b', Does::Back), ('n', Does::Next)] {
            let now = Instant::now();
            let (mut modes, did) = led(verb, now);
            assert_eq!(did, [does]);
            assert_eq!(modes.mode, Mode::Normal);
            // Held, it repeats a fifth of a second on, then fast.
            let mut at = now;
            for wait in [200, 25] {
                at += Duration::from_millis(wait);
                assert!(modes.still_held(&letter(verb), at), "{verb} held was typed");
            }
            // Pressed again while its cell opens, and held, it's still
            // nobody's.
            let late = at + Duration::from_secs(2);
            modes.waited(&letter(verb), late);
            assert!(
                modes.still_held(&letter(verb), late + Duration::from_millis(200)),
                "{verb} pressed again as its cell opened repeated"
            );
            // Read just after the node's answer, long after it was last
            // pressed, it's nobody's, as Return is there.
            let answered = late + Duration::from_secs(5);
            modes.answered(answered);
            let soon = answered + Duration::from_millis(300);
            assert!(
                modes.still_held(&letter(verb), soon),
                "{verb} was typed unseen"
            );
            // Long after, it's a key pressed anew.
            let after = answered + Duration::from_secs(2);
            assert!(
                !modes.still_held(&letter(verb), after),
                "{verb} long after was held"
            );
        }
    }

    #[test]
    fn alt_n_takes_the_keys_from_a_cell_and_asks_for_the_next_in_one_press() {
        let chord = key(KeyCode::Char('n'), KeyModifiers::ALT);
        let let_go = released(KeyCode::Char('n'), KeyModifiers::ALT);
        let now = Instant::now();
        // From a cell, with the first of the two that leave one held:
        // nothing of either reaches the cell.
        let mut modes = Modes::default();
        let first = key(KeyCode::Char('\\'), CONTROL);
        assert_eq!(modes.take(&first, pi(), now), []);
        assert!(!modes.still_held(&chord, now), "Alt+N was nobody's");
        assert_eq!(modes.take(&chord, pi(), now), [Does::Next]);
        assert_eq!(modes.mode, Mode::Normal);
        // Held, it's the key that asked, and goes on to no cell more;
        // let go, it's held no more and still says nothing.
        let mut at = now;
        for wait in [200, 25] {
            at += Duration::from_millis(wait);
            assert!(modes.still_held(&chord, at), "Alt+N held went on");
        }
        assert!(modes.still_held(&let_go, at), "its release was said");
        // Pressed anew it goes on, from Normal as from a cell.
        assert!(!modes.still_held(&chord, at), "Alt+N anew was nobody's");
        assert_eq!(modes.take(&chord, pi(), at), [Does::Next]);
        assert_eq!(modes.mode, Mode::Normal);
        // A cell that never heard it pressed never hears it let go.
        let mut modes = Modes::default();
        assert_eq!(modes.take(&let_go, pi(), now), []);
        assert_eq!(modes.mode, Mode::Cell);
        // After the leader it's no verb, as no key under Alt is.
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter(' '), chord.clone()]), []);
        // It goes on to the next whatever was typed ahead of a cell
        // opened, as Escape is heard through it: it reaches no cell.
        let answered = now + Duration::from_secs(1);
        let soon = answered + Duration::from_millis(200);
        let mut modes = typed_ahead_of(now, answered);
        assert!(!modes.still_held(&chord, soon), "Alt+N was held");
        assert_eq!(modes.take(&chord, pi(), soon), [Does::Next]);
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn what_is_typed_on_from_ahead_of_the_answer_is_nobody_s_until_it_pauses() {
        // A line begun while a slow node was waited on, its Return
        // among it, goes on past the answer: none of it is a key.
        let now = Instant::now();
        let mut modes = chose(now);
        let mut at = now + Duration::from_secs(1);
        modes.waited(&letter('h'), at);
        modes.answered(at + Duration::from_millis(50));
        for typed in [letter('e'), letter('y'), key(KeyCode::Enter, NONE)] {
            at += Duration::from_millis(300);
            assert!(modes.still_held(&typed, at), "{typed:?} reached the cell");
        }
        // Half a second with no key ends it: the next is the cell's.
        at += HELD + Duration::from_millis(1);
        assert!(
            !modes.still_held(&letter('o'), at),
            "o after a pause was held"
        );
        // A chord pressed as it opened and held past the answer is
        // nobody's too, Ctrl+C pressed to call it off among them.
        let mut modes = chose(now);
        let stop = key(KeyCode::Char('c'), CONTROL);
        let mut at = now + Duration::from_secs(1);
        modes.waited(&stop, at);
        modes.answered(at + Duration::from_millis(50));
        for _ in 0..3 {
            at += Duration::from_millis(300);
            assert!(modes.still_held(&stop, at), "Ctrl+C held was typed");
        }
        // The Escape a cell would be sent, read just after the
        // answer, was pressed for what he saw before it, and is
        // nobody's.
        let mut modes = chose(now);
        let answered = now + Duration::from_secs(1);
        modes.answered(answered);
        let escape = key(KeyCode::Esc, SHIFT);
        let soon = answered + Duration::from_millis(200);
        assert!(modes.still_held(&escape, soon), "Escape reached the cell");
        // So is what he types on from it, meant for the cell he
        // left, and a paste among it, until it pauses.
        let paste = Event::Paste("p\nq\n".to_owned());
        let mut at = soon;
        for typed in [letter('i'), paste.clone(), key(KeyCode::Enter, NONE)] {
            at += Duration::from_millis(300);
            assert!(modes.still_held(&typed, at), "{typed:?} reached the cell");
        }
        let after = at + Duration::from_secs(2);
        assert!(
            !modes.still_held(&escape, after),
            "Escape long after was held"
        );
        assert!(
            !modes.still_held(&paste, after),
            "a paste long after was held"
        );
        // A paste read just after the answer is nobody's as Return is.
        // Escape alone isn't: it reaches no cell, and takes the keys.
        let mut modes = chose(now);
        modes.answered(answered);
        assert!(modes.still_held(&paste, soon), "a paste reached the cell");
        let takes = key(KeyCode::Esc, NONE);
        assert!(!modes.still_held(&takes, soon), "Escape was held");
        // And a paste made while the cell opened is typed ahead.
        let mut modes = chose(now);
        modes.waited(&paste, answered);
        assert!(modes.still_held(&letter('s'), soon), "s reached the cell");
        // Called off, an opening holds nothing back.
        let mut modes = chose(now);
        modes.waited(&letter('h'), at);
        modes.called_off();
        assert!(
            !modes.still_held(&letter('i'), at),
            "i after Escape was held"
        );
    }

    #[test]
    fn a_key_held_from_before_a_cell_drew_doesn_t_wind_the_half_second_back() {
        let drew = Instant::now();
        let began = drew.checked_sub(Duration::from_secs(60));
        let began = began.expect("a clock a minute old");
        let mut modes = Modes::default();
        modes.opened_unnamed(drew);
        // Read by the terminal as the window began, heard after the
        // cell's first draw: it is nobody's, and so is what's typed
        // within half a second of the draw, however long ago it began.
        assert!(modes.still_held(&letter('y'), began), "a key held was sent");
        let soon = drew + Duration::from_millis(400);
        assert!(
            modes.still_held(&letter('n'), soon),
            "the half second was counted from before the cell drew"
        );
        let later = soon + Duration::from_secs(1);
        assert!(
            !modes.still_held(&letter('n'), later),
            "the keys never came"
        );
    }

    #[test]
    fn alt_n_tapped_again_as_soon_as_the_node_answers_goes_on_to_the_next() {
        let chord = key(KeyCode::Char('n'), KeyModifiers::ALT);
        let let_go = released(KeyCode::Char('n'), KeyModifiers::ALT);
        let now = Instant::now();
        let mut modes = Modes::default();
        assert_eq!(modes.take(&chord, pi(), now), [Does::Next]);
        assert!(modes.still_held(&let_go, now), "its release was said");
        // Tapped while the cell opens it asks for no cell more, and
        // the cell is shown with the keys the window's.
        let opening = now + Duration::from_millis(100);
        modes.waited(&chord, opening);
        modes.waited(&let_go, opening);
        let answered = now + Duration::from_millis(200);
        modes.answered(answered);
        modes.keep();
        // Tapped again before he could have read the cell shown, it
        // goes on all the same: the keys were never that cell's.
        let soon = answered + Duration::from_millis(200);
        assert!(
            !modes.still_held(&chord, soon),
            "Alt+N tapped again was taken for nothing"
        );
        assert_eq!(modes.take(&chord, pi(), soon), [Does::Next]);
        // Held on from that press, it's the key that asked once more.
        let held = soon + Duration::from_millis(200);
        assert!(modes.still_held(&chord, held), "Alt+N held went on");
        // A terminal that says no key let go can't tell a tap from a
        // key held, so there the half second after the answer stands.
        let mut modes = Modes::default();
        assert_eq!(modes.take(&chord, pi(), now), [Does::Next]);
        modes.answered(answered);
        modes.keep();
        assert!(
            modes.still_held(&chord, soon),
            "Alt+N never let go went on unseen"
        );
    }

    #[test]
    fn alt_n_pressed_again_and_held_as_a_cell_opens_asks_for_none_after_the_one_shown() {
        let chord = key(KeyCode::Char('n'), KeyModifiers::ALT);
        let let_go = released(KeyCode::Char('n'), KeyModifiers::ALT);
        let repeat = Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char('n'),
            KeyModifiers::ALT,
            KeyEventKind::Repeat,
        ));
        let now = Instant::now();
        let mut modes = Modes::default();
        assert_eq!(modes.take(&chord, pi(), now), [Does::Next]);
        assert!(modes.still_held(&let_go, now), "its release was said");
        // Pressed again while the cell opens, and kept down.
        modes.waited(&chord, now + Duration::from_millis(100));
        let answered = now + Duration::from_millis(200);
        modes.answered(answered);
        modes.keep();
        // Its repeats are the key that asked, held: none goes on past
        // the cell just shown, in the half second after or later.
        for after in [200, 900, 1_000] {
            let then = answered + Duration::from_millis(after);
            assert!(
                modes.still_held(&repeat, then),
                "Alt+N held {after} ms past the answer went on to another cell"
            );
        }
        // Let go and pressed anew, it goes on.
        let anew = answered + Duration::from_secs(2);
        assert!(modes.still_held(&let_go, anew), "its release was said");
        assert!(
            !modes.still_held(&chord, anew),
            "Alt+N pressed anew was taken for nothing"
        );
        assert_eq!(modes.take(&chord, pi(), anew), [Does::Next]);
    }

    #[test]
    fn alt_n_tapped_as_a_cell_opens_and_let_go_after_the_answer_goes_on_when_tapped_again() {
        let chord = key(KeyCode::Char('n'), KeyModifiers::ALT);
        let let_go = released(KeyCode::Char('n'), KeyModifiers::ALT);
        let now = Instant::now();
        let mut modes = Modes::default();
        assert_eq!(modes.take(&chord, pi(), now), [Does::Next]);
        assert!(modes.still_held(&let_go, now), "its release was said");
        // Pressed again while the cell opens, and let go only once the
        // node has answered: a tap that straddles the answer.
        modes.waited(&chord, now + Duration::from_millis(100));
        let answered = now + Duration::from_millis(200);
        modes.answered(answered);
        modes.keep();
        let let_go_at = answered + Duration::from_millis(50);
        assert!(
            modes.still_held(&let_go, let_go_at),
            "its release after the answer was said"
        );
        // The next tap, however soon, is a press anew and goes on.
        let soon = answered + Duration::from_millis(150);
        assert!(
            !modes.still_held(&chord, soon),
            "Alt+N tapped anew after a tap that straddled the answer was dropped"
        );
        assert_eq!(modes.take(&chord, pi(), soon), [Does::Next]);
    }

    #[test]
    fn alt_n_under_the_finder_takes_nothing_and_ends_no_guard_on_what_was_typed_ahead() {
        let chord = key(KeyCode::Char('n'), KeyModifiers::ALT);
        let now = Instant::now();
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f')]);
        assert_eq!(modes.mode, Mode::Find(String::new()));
        // The window opened with the finder over a cell he didn't
        // name: what he typed as it started is nobody's to its end.
        modes.opened_unnamed(now);
        let soon = now + Duration::from_millis(100);
        assert!(
            modes.still_held(&chord, soon),
            "Alt+N under the finder was heard"
        );
        let on = soon + Duration::from_millis(100);
        assert!(
            modes.still_held(&letter('x'), on),
            "what was typed on from Alt+N under the finder was typed into it"
        );
        assert_eq!(modes.mode, Mode::Find(String::new()));
    }

    #[test]
    fn alt_n_leaves_nothing_held_to_be_sent_once_a_cell_has_the_keys_again() {
        let chord = key(KeyCode::Char('n'), KeyModifiers::ALT);
        let now = Instant::now();
        let mut modes = Modes::default();
        let first = key(KeyCode::Char('\\'), CONTROL);
        assert_eq!(modes.take(&first, pi(), now), []);
        assert_eq!(modes.take(&chord, pi(), now), [Does::Next]);
        // The first of the two that leave a cell was held when the
        // chord took the keys. Sent on ahead of the next key typed, a
        // shell would read it as a signal to quit.
        let later = now + Duration::from_secs(2);
        modes.take(&letter('i'), pi(), later);
        modes.take(&released(KeyCode::Char('i'), NONE), pi(), later);
        assert_eq!(modes.mode, Mode::Cell, "i gave the cell no keys");
        assert_eq!(
            modes.take(&letter('x'), pi(), later),
            [Does::Send(b"x".to_vec())],
            "the cell was sent more than the letter typed"
        );
    }

    /// The modes of a window whose finder chose a cell, heard a letter
    /// typed ahead and then the node's answer, and showed the cell
    /// with the keys the window's, as every cell is shown.
    fn typed_ahead_of(now: Instant, answered: Instant) -> Modes {
        let mut modes = chose(now);
        modes.waited(&letter('h'), answered);
        modes.answered(answered);
        modes.keep();
        modes
    }

    #[test]
    fn escape_and_the_two_split_by_the_answer_are_heard_whatever_was_typed_ahead() {
        let now = Instant::now();
        let answered = now + Duration::from_secs(1);
        let soon = answered + Duration::from_millis(200);
        let first = key(KeyCode::Char('\\'), CONTROL);
        let second = key(KeyCode::Char('n'), CONTROL);
        // Escape is heard whatever was typed ahead, since it reaches
        // no cell: it ends what was nobody's, and the next key is his.
        let mut modes = typed_ahead_of(now, answered);
        assert!(modes.still_held(&letter('x'), soon), "x typed on was a key");
        let takes = key(KeyCode::Esc, NONE);
        assert!(!modes.still_held(&takes, soon), "Escape was held");
        modes.take(&takes, pi(), soon);
        assert_eq!(modes.mode, Mode::Normal);
        assert!(!modes.still_held(&letter('j'), soon), "j was held");
        // Ctrl+\ then Ctrl+N split by the node's answer are the pair
        // still, the first read while the cell opened: the second is
        // no key of Normal's however long after the answer it's read.
        // A key or a paste between them, on either side of the answer,
        // and they're no pair: the second is a key like any by then.
        let x = letter('x');
        let pasted = Event::Paste("x".to_owned());
        let split = [
            (None, None),
            (Some(&x), None),
            (None, Some(&x)),
            (Some(&pasted), None),
            (None, Some(&pasted)),
        ];
        for (before, after) in split {
            let mut modes = chose(now);
            modes.waited(&first, answered);
            modes.waited(&released(KeyCode::Char('\\'), CONTROL), answered);
            if let Some(before) = before {
                modes.waited(before, answered);
            }
            modes.answered(answered);
            modes.keep();
            if let Some(after) = after {
                assert!(modes.still_held(after, soon), "x was a key");
            }
            let long_after = answered + Duration::from_secs(60);
            let pair = before.or(after).is_none();
            assert_eq!(
                modes.still_held(&second, long_after),
                pair,
                "Ctrl+N after {before:?}, the answer and {after:?}"
            );
            assert_eq!(modes.mode, Mode::Normal);
        }
        // Both read while the cell opened are typed ahead and no
        // more: what's typed on from them is nobody's, as from any.
        let mut modes = chose(now);
        for ahead in [&first, &second] {
            modes.waited(ahead, answered);
        }
        modes.answered(answered);
        modes.keep();
        assert_eq!(modes.mode, Mode::Normal);
        assert!(modes.still_held(&letter('x'), soon), "x typed on was a key");
        // Ctrl+\ typed on from what was typed ahead is nobody's as
        // the rest is, and is sent to no cell once one has the keys.
        let mut modes = typed_ahead_of(now, answered);
        assert!(modes.still_held(&first, soon), "Ctrl+\\ was a key");
        let later = soon + Duration::from_secs(2);
        for key in [letter('i'), released(KeyCode::Char('i'), NONE)] {
            assert!(!modes.still_held(&key, later), "{key:?} was held");
            modes.take(&key, pi(), later);
        }
        assert_eq!(modes.mode, Mode::Cell, "i gave the cell no keys");
        let sent = modes.take(&letter('y'), pi(), later);
        assert_eq!(sent.len(), 1, "Ctrl+\\ went with y: {sent:?}");
    }

    #[test]
    fn a_note_of_the_counts_is_old_once_they_change_and_one_that_follows_it_isn_t() {
        let counts = ["no other cell needs you"];
        let mut modes = normal();
        modes.stand_on_the_counts(&counts);
        modes.counted();
        assert_eq!(modes.note, None, "the note outlived the count it said");
        // A key's own note takes its place and says nothing of them.
        modes.stand_on_the_counts(&counts);
        modes.take(&letter('K'), pi(), Instant::now());
        modes.counted();
        assert_eq!(noted(&modes), ["K not here"], "what K says, counted");
        // Nor does a note the window stands on the cell after it.
        let mut modes = normal();
        modes.stand_on_the_counts(&counts);
        modes.stand(&["GATE01 is gone"]);
        modes.counted();
        assert_eq!(noted(&modes), ["GATE01 is gone"]);
    }

    #[test]
    fn the_letter_that_asked_is_another_key_under_ctrl_and_does_its_own_work() {
        // Space b, then Ctrl+B at once and held: Normal's screen back.
        let now = Instant::now();
        let (mut modes, _) = led('b', now);
        let back = key(KeyCode::Char('b'), CONTROL);
        let mut at = now;
        for wait in [100, 200, 25] {
            at += Duration::from_millis(wait);
            assert!(!modes.still_held(&back, at), "Ctrl+B was taken for b held");
            assert_eq!(
                modes.take(&back, pi(), at),
                [Does::Scroll(Move::Screens(1))]
            );
        }
    }

    #[test]
    fn return_read_just_after_the_answer_is_nobody_s_whichever_key_asked() {
        let now = Instant::now();
        let (mut modes, _) = led('n', now);
        modes.answered(now + Duration::from_secs(1));
        let enter = key(KeyCode::Enter, NONE);
        let soon = now + Duration::from_millis(1300);
        assert!(modes.still_held(&enter, soon), "Return was taken unseen");
        // Another key ends it, for Return and for itself.
        assert!(!modes.still_held(&letter('x'), soon), "x was swallowed");
        assert!(!modes.still_held(&enter, soon), "Return after x was held");
    }

    #[test]
    fn the_key_that_asked_is_still_that_key_once_let_go_and_no_longer_held() {
        // A terminal that says releases says one of a letter where the
        // cell asked for every key's.
        let now = Instant::now();
        let (mut modes, _) = led('n', now);
        let let_go = released(KeyCode::Char('n'), NONE);
        let soon = now + Duration::from_millis(80);
        assert!(modes.still_held(&let_go, soon), "the release was heard");
        // Let go while its cell opens, as the window hears it then,
        // it's let go as well; pressed anew once the cell is open,
        // it's a new press, however soon after.
        modes.waited(&let_go, soon);
        let anew = soon + Duration::from_millis(100);
        assert!(
            !modes.still_held(&letter('n'), anew),
            "a key let go was taken for one still held"
        );
    }

    #[test]
    fn the_leader_s_w_closes_and_a_key_that_is_no_verb_says_so_and_does_nothing() {
        let mut modes = normal();
        assert_eq!(
            pressed(&mut modes, &[letter(' '), letter('w')]),
            [Does::Leave]
        );
        let mut modes = normal();
        // Space g is no verb, and is no start of gg either.
        assert_eq!(
            pressed(&mut modes, &[letter(' '), letter('g'), letter('g')]),
            []
        );
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter(' '), letter('x')]), []);
        assert_eq!(
            modes.note,
            Some(parts(&[
                "Space x not here",
                "b back",
                "f find",
                "n next",
                "w close",
                "? keys"
            ]))
        );
        let mut modes = normal();
        assert_eq!(
            pressed(
                &mut modes,
                &[letter(' '), key(KeyCode::Esc, NONE), letter('f')]
            ),
            [],
            "Escape didn't cancel the leader"
        );
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn the_finder_s_keys_type_what_s_sought_move_the_choice_open_it_and_cancel() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f')]);
        let typed = pressed(&mut modes, &[letter('g'), letter('a'), letter('T')]);
        assert_eq!(typed, vec![Does::Choose(Step::First); 3]);
        assert_eq!(modes.mode, Mode::Find("gaT".to_owned()));
        let moved = pressed(
            &mut modes,
            &[
                key(KeyCode::Down, NONE),
                key(KeyCode::Char('n'), CONTROL),
                key(KeyCode::Char('j'), CONTROL),
                key(KeyCode::Up, NONE),
                key(KeyCode::Char('p'), CONTROL),
                key(KeyCode::Char('k'), CONTROL),
            ],
        );
        let (on, back) = (Does::Choose(Step::By(1)), Does::Choose(Step::By(-1)));
        assert_eq!(
            moved,
            [on.clone(), on.clone(), on, back.clone(), back.clone(), back]
        );
        assert_eq!(modes.mode, Mode::Find("gaT".to_owned()), "a move typed");
        // Shift held with an arrow pages the chosen row's side, the
        // choice and what's typed staying as they are.
        let (on, back) = (key(KeyCode::Down, SHIFT), key(KeyCode::Up, SHIFT));
        let paged = pressed(&mut modes, &[on, back]);
        assert_eq!(paged, [Does::Side(1), Does::Side(-1)]);
        assert_eq!(modes.mode, Mode::Find("gaT".to_owned()), "a page typed");
        pressed(&mut modes, &[key(KeyCode::Backspace, NONE)]);
        assert_eq!(modes.mode, Mode::Find("ga".to_owned()));
        pressed(&mut modes, &[letter(' '), letter('x'), letter('y')]);
        pressed(&mut modes, &[key(KeyCode::Char('w'), CONTROL)]);
        assert_eq!(modes.mode, Mode::Find("ga ".to_owned()));
        pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]);
        assert_eq!(modes.mode, Mode::Find(String::new()));
        // Backspace on nothing stays in the finder, as his own does.
        pressed(&mut modes, &[key(KeyCode::Backspace, NONE)]);
        assert_eq!(modes.mode, Mode::Find(String::new()));
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Enter, NONE)]),
            [Does::Open]
        );
        // Ctrl+C leaves the line as Escape does: the typing stops,
        // and the finder stays.
        pressed(&mut modes, &[letter('m')]);
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Char('c'), CONTROL)]),
            [],
            "Ctrl+C did more than stop the typing"
        );
        assert_eq!(modes.mode, Mode::Listed("m".to_owned()));
    }

    #[test]
    fn escape_in_the_finder_stops_the_typing_and_its_list_takes_the_keys_vim_moves_by() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f')]);
        pressed(&mut modes, &[letter('g'), letter('a')]);
        let listed = Mode::Listed("ga".to_owned());
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert_eq!(modes.mode, listed, "Escape left the finder at once");
        let moving = "jk3jGggnN".chars().map(letter);
        let paging = "dufb".chars().map(|by| key(KeyCode::Char(by), CONTROL));
        let named = [KeyCode::PageDown, KeyCode::PageUp].map(|code| key(code, NONE));
        let all: Vec<Event> = moving.chain(paging).chain(named).collect();
        let moved = pressed(&mut modes, &all);
        let steps = [
            Step::By(1),
            Step::By(-1),
            Step::By(3),
            Step::By(i32::MAX),
            Step::By(i32::MIN),
            Step::Round(1),
            Step::Round(-1),
            Step::Pages(1),
            Step::Pages(-1),
            Step::Pages(2),
            Step::Pages(-2),
            Step::Pages(2),
            Step::Pages(-2),
        ];
        assert_eq!(moved, steps.map(Does::Choose));
        // A count before half a page is that many rows, as it's that
        // many lines in his editor, and before a page that many pages.
        let counted = [
            letter('3'),
            key(KeyCode::Char('d'), CONTROL),
            letter('3'),
            key(KeyCode::Char('u'), CONTROL),
            letter('3'),
            key(KeyCode::Char('f'), CONTROL),
            letter('3'),
            key(KeyCode::PageUp, NONE),
        ];
        let steps = [Step::By(3), Step::By(-3), Step::Pages(6), Step::Pages(-6)];
        assert_eq!(pressed(&mut modes, &counted), steps.map(Does::Choose));
        // One before a key that goes a row, or round the list, goes
        // that many.
        let by_count = [
            (letter('n'), Step::Round(2)),
            (letter('N'), Step::Round(-2)),
            (key(KeyCode::Down, NONE), Step::By(2)),
            (key(KeyCode::Up, NONE), Step::By(-2)),
            (key(KeyCode::Char('n'), CONTROL), Step::By(2)),
            (key(KeyCode::Char('k'), CONTROL), Step::By(-2)),
        ];
        for (moves, step) in by_count {
            let twice = [letter('2'), moves];
            assert_eq!(pressed(&mut modes, &twice), [Does::Choose(step)]);
        }
        // And one before a key that pages the chosen row's side
        // pages it that many, the choice staying where it is.
        let (on, back) = (key(KeyCode::Down, SHIFT), key(KeyCode::Up, SHIFT));
        let paged = pressed(&mut modes, &[on, letter('2'), back]);
        assert_eq!(paged, [Does::Side(1), Does::Side(-2)]);
        // A count before G or g g names a row, and waits with the g.
        assert_eq!(
            pressed(&mut modes, &[letter('4'), letter('G')]),
            [Does::Choose(Step::Row(4))]
        );
        assert_eq!(pressed(&mut modes, &[letter('2'), letter('g')]), []);
        assert_eq!(noted(&modes), [""; 0], "2 g was said while it waits");
        assert_eq!(
            pressed(&mut modes, &[letter('g')]),
            [Does::Choose(Step::Row(2))]
        );
        // A key that isn't the list's says so, and types nothing.
        assert_eq!(pressed(&mut modes, &[letter('x')]), []);
        assert_eq!(noted(&modes), ["x not here"], "what x says over a list");
        assert_eq!(modes.mode, listed, "a key of no meaning typed");
        // A key that makes no pair with a waiting g is spent with it.
        assert_eq!(pressed(&mut modes, &[letter('g'), letter('j')]), []);
        assert_eq!(noted(&modes), ["g j not here"], "both keys, and no more");
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Choose(Step::By(1))],
            "the g waited past a key that made no pair with it"
        );
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Enter, NONE)]),
            [Does::Open]
        );
    }

    #[test]
    fn the_keys_that_type_go_back_to_the_finder_s_prompt_from_its_list() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f')]);
        pressed(&mut modes, &[letter('g'), letter('a')]);
        // i, a and their capitals take the typing up where it stopped.
        for again in ['i', 'a', 'I', 'A'] {
            pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
            assert_eq!(pressed(&mut modes, &[letter(again)]), []);
            assert_eq!(modes.mode, Mode::Find("ga".to_owned()), "{again}");
        }
        // / and ? begin the find afresh, as they begin a search.
        for afresh in ['/', '?'] {
            pressed(&mut modes, &[letter('g'), key(KeyCode::Esc, NONE)]);
            assert_eq!(
                pressed(&mut modes, &[letter(afresh)]),
                [Does::Choose(Step::First)],
                "{afresh}"
            );
            assert_eq!(modes.mode, Mode::Find(String::new()), "{afresh}");
        }
        // A paste is the prompt's, and in the list is nobody's.
        pressed(&mut modes, &[letter('g'), key(KeyCode::Esc, NONE)]);
        let pasted = Event::Paste("jjG\r".to_owned());
        assert_eq!(modes.take(&pasted, TermMode::empty(), Instant::now()), []);
        assert_eq!(modes.mode, Mode::Listed("g".to_owned()), "a paste typed");
    }

    #[test]
    fn minus_goes_out_a_level_from_the_finder_s_list_and_is_typed_at_its_prompt() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f')]);
        // At the prompt it is a character of what he types.
        pressed(&mut modes, &[letter('g'), letter('-')]);
        assert_eq!(modes.mode, Mode::Find("g-".to_owned()));
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(pressed(&mut modes, &[letter('-')]), [Does::Out]);
        let kept = Mode::Listed("g-".to_owned());
        assert_eq!(modes.mode, kept, "the window says what's typed out there");
        // Gone out or in, the keys stay whose they were.
        modes.relisted("need".to_owned());
        assert_eq!(modes.mode, Mode::Listed("need".to_owned()));
        pressed(&mut modes, &[letter('i')]);
        modes.relisted(String::new());
        assert_eq!(modes.mode, Mode::Find(String::new()));
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        // Held with Control it is no key of the list's, as any other.
        let held = key(KeyCode::Char('-'), CONTROL);
        assert_eq!(pressed(&mut modes, &[held]), []);
        assert_eq!(noted(&modes), ["Ctrl+- not here"], "what Ctrl+- says");
    }

    #[test]
    fn ctrl_and_caret_in_the_finder_s_list_asks_for_the_cell_before_or_a_buffer_by_its_number() {
        let list = || {
            let mut modes = normal();
            pressed(&mut modes, &[letter(' '), letter('f')]);
            pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
            modes
        };
        // As a terminal says the key: the caret, the 6 it is on, or
        // the caret with the Shift it takes.
        for (code, held) in [('^', CONTROL), ('6', CONTROL), ('^', CONTROL | SHIFT)] {
            let mut modes = list();
            let caret = key(KeyCode::Char(code), held);
            assert_eq!(pressed(&mut modes, from_ref(&caret)), [Does::Back]);
            // The list keeps the keys until the window opens a cell.
            assert_eq!(modes.mode, Mode::Listed(String::new()), "{code} left");
            assert_eq!(modes.note, None, "{code} spoke");
            pressed(&mut modes, &[letter('1'), letter('2')]);
            assert_eq!(
                pressed(&mut modes, from_ref(&caret)),
                [Does::Numbered(12, Counted::Key)],
                "{code} after a count"
            );
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Choose(Step::By(1))],
                "the count outlived {code}"
            );
        }
        // After a pair's first key it is no key of the list's, and
        // neither is the caret alone.
        let mut modes = list();
        pressed(&mut modes, &[letter('g')]);
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Char('^'), CONTROL)]), []);
        assert_eq!(noted(&modes), ["g Ctrl+^ not here"], "after a g");
        assert_eq!(pressed(&mut modes, &[letter('^')]), []);
        assert_eq!(noted(&modes), ["^ not here"], "with no Ctrl held");
    }

    #[test]
    fn escape_closes_nothing_in_the_finder_s_list_and_colon_q_and_zz_close_the_finder() {
        let escape = key(KeyCode::Esc, NONE);
        let listed = Mode::Listed("ga".to_owned());
        let list = || {
            let mut modes = normal();
            pressed(&mut modes, &[letter(' '), letter('f')]);
            pressed(&mut modes, &[letter('g'), letter('a'), escape.clone()]);
            modes
        };
        // Escape cancels a waiting key or a count, and at rest does
        // nothing at all, held or pressed again.
        let mut modes = list();
        for waiting in ["g", "Z", "12", "", ""] {
            let keys: Vec<Event> = waiting.chars().map(letter).collect();
            pressed(&mut modes, &keys);
            assert_eq!(pressed(&mut modes, from_ref(&escape)), [], "{waiting}");
            assert_eq!(modes.mode, listed, "Escape after {waiting:?} left");
            assert_eq!(modes.note, None, "Escape after {waiting:?} spoke");
        }
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Choose(Step::By(1))],
            "a count outlived the Escape that cancelled it"
        );
        // Z Z closes the finder, and the window stays.
        assert_eq!(pressed(&mut modes, &[letter('Z')]), []);
        assert_eq!(noted(&modes), [""; 0], "Z was said while it waits");
        assert_eq!(pressed(&mut modes, &[letter('Z')]), []);
        assert_eq!(modes.mode, Mode::Normal, "Z Z left the finder up");
        // So does :q, where the same line in normal closes the window,
        // and the menu over the line says which of the two it closes
        // here.
        let mut modes = list();
        assert_eq!(pressed(&mut modes, &[letter(':')]), []);
        assert_eq!(modes.under(), Some("ga"), "the list left with the line");
        assert_eq!(modes.note, None, "the line named the commands");
        pressed(&mut modes, &[letter('q'), letter('u')]);
        let menu = modes.suggested().expect("a menu over the line");
        let quit = (menu.rows[0].word.as_str(), menu.rows[0].about.as_str());
        assert_eq!(quit, ("quit", "closes the finder"));
        pressed(&mut modes, &[key(KeyCode::Backspace, NONE)]);
        pressed(&mut modes, &[key(KeyCode::Backspace, NONE)]);
        let quit = [letter('q'), key(KeyCode::Enter, NONE)];
        assert_eq!(pressed(&mut modes, &quit), [], ":q closed the window");
        assert_eq!(modes.mode, Mode::Normal, ":q left the finder up");
        assert_eq!(pressed(&mut modes, &[letter(':')]), []);
        assert_eq!(pressed(&mut modes, &quit), [Does::Leave]);
        // Any other command, and a line given up, leave him in the list.
        let unlit = [letter(':'), letter('n'), letter('o'), letter('h')];
        for (ends, does) in [
            (key(KeyCode::Enter, NONE), vec![Does::Seek(Seek::Unlights)]),
            (escape.clone(), vec![]),
            (key(KeyCode::Char('c'), CONTROL), vec![]),
        ] {
            let mut modes = list();
            pressed(&mut modes, &unlit);
            assert_eq!(pressed(&mut modes, from_ref(&ends)), does, "{ends:?}");
            assert_eq!(modes.mode, listed, "{ends:?} left the list");
            assert_eq!(modes.under(), None, "{ends:?} kept the line's list");
        }
        let mut modes = list();
        pressed(&mut modes, &[letter(':'), key(KeyCode::Backspace, NONE)]);
        assert_eq!(modes.mode, listed, "erasing past the line's start");
        pressed(&mut modes, &[letter(':'), letter('x')]);
        pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        let unknown = "E492: Not an editor command: x";
        assert_eq!(noted(&modes), [unknown], "what :x says over a list");
        assert_eq!(modes.mode, listed, "a command nobody knows left the list");
    }

    #[test]
    fn a_key_that_closed_the_finder_or_ran_a_command_over_it_does_no_more_held() {
        let list = || {
            let mut modes = normal();
            pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
            pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
            modes
        };
        let enter = key(KeyCode::Enter, NONE);
        // Z Z closes the finder, and the same pair in normal closes
        // the window; Return runs a command over the list, and in the
        // list opens the cell chosen, or in normal gives the cell the
        // keys. Held, each repeats a fifth of a second on, then fast.
        let closes = [("Z", letter('Z')), (":q", enter.clone()), (":noh", enter)];
        for (typed, last) in closes {
            let mut modes = list();
            let before: Vec<Event> = typed.chars().map(letter).collect();
            pressed(&mut modes, &before);
            let done = Instant::now();
            modes.take(&last, pi(), done);
            let rests = if typed == ":noh" {
                Mode::Listed("g".to_owned())
            } else {
                Mode::Normal
            };
            assert_eq!(modes.mode, rests, "{typed}");
            let mut at = done;
            for wait in [200, 25, 25] {
                at += Duration::from_millis(wait);
                assert!(modes.still_held(&last, at), "{typed} held went on");
            }
            // Pressed anew, it's a key like any.
            let anew = at + Duration::from_secs(1);
            assert!(!modes.still_held(&last, anew), "{typed} anew was held");
        }
        // And Z Z pressed anew closes the window, as it does in normal.
        let mut modes = list();
        pressed(&mut modes, &[letter('Z'), letter('Z')]);
        let anew = Instant::now() + Duration::from_secs(1);
        let pair = [letter('Z'), letter('Z')];
        let held: Vec<bool> = pair.iter().map(|key| modes.still_held(key, anew)).collect();
        assert_eq!(held, [false, false], "Z Z pressed anew was nobody's");
        assert_eq!(pressed(&mut modes, &pair), [Does::Leave]);
    }

    #[test]
    fn a_command_line_the_window_stood_down_over_the_list_forgets_the_list() {
        // A window shrunk too small to float a finder stands him on
        // the cell, whatever line was open over the list: the finder
        // is gone, so the next :q is the window's.
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter(':')]);
        assert_eq!(modes.under(), Some("g"), "the list left with the line");
        modes.stand(&["no room to find"]);
        let quit = [letter(':'), letter('q'), key(KeyCode::Enter, NONE)];
        assert_eq!(pressed(&mut modes, &quit[..1]), [], "the line didn't open");
        assert_eq!(
            modes.note, None,
            "what was said outlived the line's opening"
        );
        assert_eq!(
            pressed(&mut modes, &quit[1..]),
            [Does::Leave],
            ":q closed a finder that had gone"
        );
    }

    #[test]
    fn keys_given_by_return_never_say_its_release_to_the_cell() {
        // Return's release is said only to a cell that asked for every
        // key as an escape code, so that is the cell this is tried on.
        let every = pi() | TermMode::REPORT_ALL_KEYS_AS_ESC;
        let now = Instant::now();
        let mut plain = Modes::default();
        assert_ne!(
            plain.take(&released(KeyCode::Enter, NONE), every, now),
            [],
            "this cell hears no release of Return, so the test proves nothing"
        );
        let mut modes = normal();
        modes.take(&key(KeyCode::Enter, NONE), every, now);
        assert_eq!(modes.mode, Mode::Cell, "Return gave the cell no keys");
        let sent: Vec<Does> = [released(KeyCode::Enter, NONE), letter('x')]
            .iter()
            .flat_map(|key| modes.take(key, every, now))
            .collect();
        assert_eq!(sent.len(), 1, "Return's release reached the cell: {sent:?}");
    }

    #[test]
    fn a_leader_left_waiting_goes_when_the_window_stands_him_on_a_cell() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' ')]);
        modes.stand(&["opening The Mirror Builds"]);
        assert_eq!(
            pressed(&mut modes, &[letter('w')]),
            [Does::Go(Motion::WordOn, 1)],
            "a w long after the leader wasn't the w it is alone"
        );
    }

    #[test]
    fn space_held_is_the_leader_waiting_still_and_a_chord_of_it_is_named() {
        let mut modes = normal();
        assert_eq!(
            pressed(&mut modes, &[letter(' '), letter(' '), letter('f')]),
            [Does::Choose(Step::First)]
        );
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), key(KeyCode::Char(' '), CONTROL)]);
        assert_eq!(
            noted(&modes),
            [
                "Space Ctrl+Space not here",
                "b back",
                "f find",
                "n next",
                "w close",
                "? keys"
            ]
        );
    }

    /// A finder's Return pressed at `now`, as the test's modes stand
    /// after it.
    fn chose(now: Instant) -> Modes {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f')]);
        let opened = modes.take(&key(KeyCode::Enter, NONE), pi(), now);
        assert_eq!(opened, [Does::Open]);
        modes
    }

    #[test]
    fn return_held_after_it_chose_a_cell_is_nobody_s_until_it_s_let_go_or_another_key_is() {
        let enter = key(KeyCode::Enter, NONE);
        let now = Instant::now();
        let mut modes = chose(now);
        // A held key first repeats a fifth of a second on, then fast; a
        // Mac's waits nearly twice that, and repeats slower.
        let mut at = now;
        for wait in [200, 25, 25, 90] {
            at += Duration::from_millis(wait);
            assert!(
                modes.still_held(&enter, at),
                "a repeat {wait} ms on wasn't held"
            );
        }
        // Tapped after longer than a repeat, it's a new Return, and so
        // is the next: tapping Return isn't holding it.
        at += REPEATS + Duration::from_millis(1);
        assert!(
            !modes.still_held(&enter, at),
            "a Return tapped was swallowed"
        );
        assert!(!modes.still_held(&enter, at), "and so was the next");
        let mut modes = chose(now);
        assert!(
            modes.still_held(&enter, now + HELD),
            "a Mac's first repeat wasn't held"
        );
        let mut modes = chose(now);
        let late = now + HELD + Duration::from_millis(1);
        assert!(
            !modes.still_held(&enter, late),
            "a Return long after was held"
        );
        // A repeat the terminal says is one is held however late.
        let mut modes = chose(now);
        let repeat = KeyEvent::new_with_kind(KeyCode::Enter, NONE, KeyEventKind::Repeat);
        assert!(
            modes.still_held(&Event::Key(repeat), late),
            "a repeat said as one wasn't held"
        );
        // Another key ends the holding; Return with Shift is no other.
        let mut modes = chose(now);
        assert!(!modes.still_held(&letter('x'), now), "x was swallowed");
        assert!(!modes.still_held(&enter, now), "Return after x was held");
        for held_with in [SHIFT, CONTROL, KeyModifiers::ALT] {
            let mut modes = chose(now);
            assert!(
                modes.still_held(&key(KeyCode::Enter, held_with), now),
                "Return held with {held_with:?} was typed"
            );
        }
        // Its release is the portal's, and ends it.
        let mut modes = chose(now);
        assert!(
            !modes.still_held(&released(KeyCode::Char('f'), NONE), now),
            "another key's release was swallowed"
        );
        assert!(
            modes.still_held(&released(KeyCode::Enter, NONE), now),
            "Return's release reached the cell"
        );
        assert!(
            !modes.still_held(&enter, now),
            "Return pressed anew was held"
        );
        // The Return that gives the keys back from Normal is held so
        // too, and the one that ends a command, which says what's wrong.
        let mut modes = normal();
        modes.take(&enter, pi(), now);
        assert!(modes.still_held(&enter, now), "Normal's repeated");
        let mut modes = normal();
        pressed(&mut modes, &[letter(':'), letter('x')]);
        modes.take(&enter, pi(), now);
        assert!(modes.still_held(&enter, now), "a command's repeated");
        let unknown = "E492: Not an editor command: x";
        assert_eq!(noted(&modes), [unknown], "what :x says, Return held");
        let mut modes = normal();
        pressed(&mut modes, &[letter('i')]);
        assert!(!modes.still_held(&enter, now), "i held a Return back");
    }

    #[test]
    fn return_pressed_again_is_held_as_the_first_was() {
        let enter = key(KeyCode::Enter, NONE);
        let now = Instant::now();
        let mut modes = chose(now);
        let late = now + Duration::from_secs(2);
        assert!(
            !modes.still_held(&enter, late),
            "a Return long after was held"
        );
        // A release heard while the cell opens is no press.
        modes.waited(&released(KeyCode::Enter, NONE), late);
        assert!(
            !modes.still_held(&enter, late + Duration::from_millis(200)),
            "a release was taken for a press"
        );
        // Whatever key is pressed while it opens may be held as the
        // cell appears: Return, or a letter typed ahead.
        for held in [enter.clone(), letter('x')] {
            modes.waited(&held, late);
            assert!(
                modes.still_held(&held, late + Duration::from_millis(200)),
                "{held:?} pressed as the cell opened repeated into it"
            );
        }
        // And every Return read in the half second after the node's
        // answer is, however long before that the cell was chosen and
        // whether or not the Return that chose it was let go.
        for let_go in [false, true] {
            let mut modes = chose(now);
            if let_go {
                assert!(
                    modes.still_held(&released(KeyCode::Enter, NONE), now),
                    "Return's release reached the cell"
                );
            }
            modes.answered(late);
            for wait in [100, 400, 500] {
                assert!(
                    modes.still_held(&enter, late + Duration::from_millis(wait)),
                    "Return {wait} ms after the cell appeared was typed into it"
                );
            }
            // A second later it's a Return of its own, and so is the
            // next: the half second isn't counted again.
            let after = late + Duration::from_millis(1500);
            assert!(
                !modes.still_held(&enter, after),
                "a Return long after was held"
            );
            let next = after + REPEATS + Duration::from_millis(1);
            assert!(!modes.still_held(&enter, next), "and so was the next");
        }
        // Another key pressed ends the half second too.
        let mut modes = chose(now);
        modes.answered(late);
        assert!(!modes.still_held(&letter('x'), late), "x was swallowed");
        assert!(!modes.still_held(&enter, late), "Return after x was held");
        let mut modes = chose(late);
        modes.answered(now);
        assert!(
            modes.still_held(&enter, late + HELD),
            "an answer counted the holding from before the last Return"
        );
    }

    #[test]
    fn a_paste_s_first_line_ends_as_any_terminal_ends_one_and_its_tab_is_a_space() {
        for (pasted, typed) in [
            ("ROOMS1\rsecond", "ROOMS1"),
            ("\r\n  ROOMS1\r\nsecond", "ROOMS1"),
            ("gate\troom", "gate room"),
            ("\n\n", ""),
            // What no prompt draws is no part of what's typed, and
            // ends no line.
            ("\u{feff}ROOMS1\u{200b}", "ROOMS1"),
            ("\u{1b}\nROOMS1", "ROOMS1"),
            // An address copied from where it was set apart from the
            // words round it, or tagged.
            ("\u{2068}ROOMS1\u{2069}", "ROOMS1"),
            ("\u{202a}ROOMS1\u{202c}\u{e0001}", "ROOMS1"),
            ("\u{2066}\u{2069}\n", ""),
        ] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(' '), letter('f')]);
            let did = pressed(&mut modes, &[Event::Paste(pasted.to_owned())]);
            assert_eq!(modes.mode, Mode::Find(typed.to_owned()), "{pasted:?}");
            // A paste that types nothing moves nothing: the choice
            // stays where it was.
            let moved = if typed.is_empty() {
                vec![]
            } else {
                vec![Does::Choose(Step::First)]
            };
            assert_eq!(did, moved, "{pasted:?}");
        }
    }

    #[test]
    fn a_paste_into_the_finder_is_typed_there_as_far_as_its_first_line() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f'), letter('r')]);
        let pasted = Event::Paste("OOMS1\u{1b}[31m\nrm -rf".to_owned());
        assert_eq!(
            pressed(&mut modes, &[pasted]),
            [Does::Choose(Step::First)],
            "a paste into the finder found nothing again"
        );
        assert_eq!(modes.mode, Mode::Find("rOOMS1[31m".to_owned()));
        // In Normal a paste is still nobody's.
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[Event::Paste("x".to_owned())]), []);
    }

    #[test]
    fn ctrl_backslash_that_was_the_cell_s_own_is_pressed_before_it_s_let_go() {
        let mut modes = Modes::default();
        let now = Instant::now();
        let typed = [
            key(KeyCode::Char('\\'), CONTROL),
            released(KeyCode::Char('\\'), CONTROL),
            letter('x'),
        ];
        let did: Vec<Does> = typed
            .iter()
            .flat_map(|key| modes.take(key, pi(), now))
            .collect();
        let sequence = |rest: &str| Does::Send([&[0x1b, b'['], rest.as_bytes()].concat());
        assert_eq!(
            did,
            [
                sequence("92;5u"),
                sequence("92;5:3u"),
                Does::Send(b"x".to_vec())
            ]
        );
    }

    #[test]
    fn ctrl_backslash_before_any_other_key_was_the_cell_s_own() {
        let mut modes = Modes::default();
        let did = pressed(&mut modes, &[key(KeyCode::Char('4'), CONTROL), letter('x')]);
        assert_eq!(did, [Does::Send(vec![0x1c]), Does::Send(b"x".to_vec())]);
        assert_eq!(modes.mode, Mode::Cell);
    }

    #[test]
    fn i_a_and_return_give_the_keys_back_to_the_cell_at_its_newest() {
        for back in [letter('i'), letter('a'), key(KeyCode::Enter, NONE)] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[back]), [Does::Scroll(Move::Bottom)]);
            assert_eq!(modes.mode, Mode::Cell);
        }
    }

    #[test]
    fn insert_gives_the_cell_the_keys_as_i_does_and_selecting_or_with_shift_it_doesn_t() {
        // Neovim 0.12.6, a terminal buffer: Insert and `3 Insert`
        // begin typing; `v Insert` selects still, and Shift+Insert
        // begins nothing.
        let insert = key(KeyCode::Insert, NONE);
        for keys in [vec![insert.clone()], vec![letter('3'), insert.clone()]] {
            let mut modes = normal();
            let did = pressed(&mut modes, &keys);
            assert_eq!(did, [Does::Scroll(Move::Bottom)], "what {keys:?} does");
            assert_eq!(modes.mode, Mode::Cell, "who has the keys after {keys:?}");
            assert_eq!(modes.count, None, "a count outlived the key it was for");
        }
        let mut modes = normal();
        let did = pressed(&mut modes, &[letter('v'), insert]);
        assert_eq!(
            did,
            [Does::Select(Span::Letters)],
            "Insert over a selection"
        );
        assert_eq!(
            modes.mode,
            Mode::Normal,
            "a selection gave the cell the keys"
        );
        assert_eq!(modes.selects(), Some(Span::Letters), "the selection ended");
        assert_eq!(noted(&modes), ["Insert not here"], "what it says there");
        let mut modes = normal();
        let did = pressed(&mut modes, &[key(KeyCode::Insert, SHIFT)]);
        assert_eq!(did, [], "what Shift+Insert does");
        assert_eq!(
            modes.mode,
            Mode::Normal,
            "Shift+Insert gave the cell the keys"
        );
    }

    #[test]
    fn delete_after_a_count_takes_its_last_figure_back_and_says_nothing() {
        // The runs themselves are held to Neovim's by chords.rs.
        let delete = key(KeyCode::Delete, NONE);
        let mut modes = normal();
        let keys = [letter('3'), letter('4'), delete.clone()];
        assert_eq!(pressed(&mut modes, &keys), [], "what 3 4 Delete does");
        assert_eq!(modes.count, Some(3), "the count after one Delete");
        assert_eq!(modes.note, None, "a figure taken back was said");
        assert_eq!(
            pressed(&mut modes, from_ref(&delete)),
            [],
            "the next Delete"
        );
        assert_eq!(modes.count, None, "a count of no figures stood");
        assert_eq!(modes.note, None, "the last figure taken back was said");
        // With no count left it is the key that would change the text.
        pressed(&mut modes, &[delete]);
        assert_eq!(
            noted(&modes).len(),
            1,
            "Delete with no count says one thing"
        );
        // Held with a key it takes no figure back.
        let mut modes = normal();
        pressed(&mut modes, &[letter('3'), key(KeyCode::Delete, SHIFT)]);
        assert_eq!(noted(&modes), ["Shift+Delete not here"], "held with Shift");
        assert_eq!(modes.count, None, "a count outlived the key it was for");
    }

    #[test]
    fn normal_sends_the_cell_no_key() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[letter('x'), letter('d'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(did, []);
        assert_eq!(modes.mode, Mode::Normal, "Escape left normal");
    }

    /// Each letter that moves Normal's cursor, with where Vim's own
    /// key goes.
    pub(super) const GOES: [(char, Motion); 20] = [
        ('h', Motion::Left),
        ('j', Motion::Down),
        ('k', Motion::Up),
        ('l', Motion::Right),
        ('w', Motion::WordOn),
        ('b', Motion::WordBack),
        ('e', Motion::WordEnd),
        ('W', Motion::BigWordOn),
        ('B', Motion::BigWordBack),
        ('E', Motion::BigWordEnd),
        ('0', Motion::LineStart),
        ('^', Motion::LineFirst),
        ('$', Motion::LineEnd),
        ('}', Motion::ParagraphOn),
        ('{', Motion::ParagraphBack),
        ('%', Motion::Match),
        ('+', Motion::FirstBelow),
        ('-', Motion::FirstAbove),
        ('_', Motion::FirstHere),
        ('|', Motion::Column),
    ];

    #[test]
    fn the_keys_that_move_in_his_editor_move_over_the_cell_and_say_nothing() {
        let mut modes = normal();
        for (typed, motion) in GOES {
            assert_eq!(
                pressed(&mut modes, &[letter(typed)]),
                [Does::Go(motion, 1)],
                "{typed} went elsewhere"
            );
            assert_eq!(modes.note, None, "{typed} said something");
            assert_eq!(modes.mode, Mode::Normal, "{typed} left Normal");
        }
        // With Control held they're other keys: none moves by it.
        let held = pressed(&mut modes, &[key(KeyCode::Char('j'), CONTROL)]);
        assert_eq!(held, [], "Ctrl+J moved as j does");
    }

    #[test]
    fn figures_before_a_key_that_moves_say_how_many_times_for_that_key_alone() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter('5')]), []);
        assert_eq!(noted(&modes), [""; 0], "a count that waits is said");
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 5)]
        );
        assert_eq!(modes.note, None, "the count is said once it's spent");
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)],
            "the count outlived its key"
        );
        assert_eq!(
            pressed(&mut modes, &[letter('3'), letter('}')]),
            [Does::Go(Motion::ParagraphOn, 3)],
            "a count before the key is so many paragraphs"
        );
        assert_eq!(
            pressed(&mut modes, &[letter('3'), letter('$')]),
            [Does::Go(Motion::LineEnd, 3)],
            "a count before a line's end is lost"
        );
        assert_eq!(
            pressed(&mut modes, &[letter('3'), letter('_')]),
            [Does::Go(Motion::FirstHere, 3)],
            "a count before _ is lost"
        );
        assert_eq!(
            pressed(&mut modes, &[letter('1'), letter('2'), letter('|')]),
            [Does::Go(Motion::Column, 12)],
            "a count before | isn't the column it names"
        );
        // One before % makes it another key: to that percent of the
        // way down, where alone it's to a bracket's other end.
        assert_eq!(
            pressed(&mut modes, &[letter('5'), letter('0'), letter('%')]),
            [Does::Scroll(Move::Percent(50))]
        );
        assert_eq!(modes.note, None, "the count is said once it's spent");
        // A 0 goes on with a count and begins none: alone it's the key
        // to the line's start.
        assert_eq!(pressed(&mut modes, &[letter('1'), letter('0')]), []);
        assert_eq!(noted(&modes), [""; 0], "1 0 was said while it waits");
        assert_eq!(
            pressed(&mut modes, &[letter('k'), letter('0')]),
            [Does::Go(Motion::Up, 10), Does::Go(Motion::LineStart, 1)]
        );
        // Escape lets a count go, as any key that takes none does.
        for lets_go in [key(KeyCode::Esc, NONE), letter('G')] {
            pressed(&mut modes, &[letter('7'), lets_go]);
            assert_eq!(
                pressed(&mut modes, &[letter('l')]),
                [Does::Go(Motion::Right, 1)],
                "a count was kept past a key that takes none"
            );
        }
        // A count longer than any screen is held to the most there is.
        let figures: Vec<Event> = "123456789".chars().map(letter).collect();
        assert_eq!(pressed(&mut modes, &figures), []);
        assert_eq!(
            pressed(&mut modes, &[letter('w')]),
            [Does::Go(Motion::WordOn, MOST)]
        );
    }

    #[test]
    fn a_count_goes_when_the_keys_leave() {
        let mut modes = normal();
        // A count typed before he gives the cell the keys isn't waiting
        // when he takes them back.
        pressed(&mut modes, &[letter('4'), letter('i')]);
        assert_eq!(modes.mode, Mode::Cell);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)],
            "a count from before the cell had the keys was kept"
        );
        // Nor is one typed before the window itself moves the keys or
        // stands on another cell, with no key of his between.
        let ways: [fn(&mut Modes); 2] = [
            |modes| modes.stand(&["no cell before this one"]),
            |modes| modes.keep(),
        ];
        for way in ways {
            let mut modes = normal();
            pressed(&mut modes, &[letter('6')]);
            way(&mut modes);
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)],
                "a count outlived the keys being moved"
            );
        }
    }

    #[test]
    fn vim_s_scrolling_keys_move_through_what_scrolled_off() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[
                key(KeyCode::Char('y'), CONTROL),
                key(KeyCode::Char('e'), CONTROL),
                key(KeyCode::Char('u'), CONTROL),
                key(KeyCode::Char('d'), CONTROL),
                key(KeyCode::Char('b'), CONTROL),
                key(KeyCode::Char('f'), CONTROL),
                letter('g'),
                letter('g'),
                letter('G'),
            ],
        );
        assert_eq!(
            did,
            [
                Move::Lines(1),
                Move::Lines(-1),
                Move::Half { back: true },
                Move::Half { back: false },
                Move::Screens(1),
                Move::Screens(-1),
                Move::Top,
                Move::Bottom,
            ]
            .map(Does::Scroll)
        );
        // A count before a line on or back is that many lines, and
        // is spent by it.
        let held = |with: char| key(KeyCode::Char(with), CONTROL);
        let twelve = [letter('1'), letter('2'), held('y'), held('y')];
        let mut counted = pressed(&mut modes, &[letter('3'), held('e')]);
        counted.extend(pressed(&mut modes, &twelve));
        let lines = [Move::Lines(-3), Move::Lines(12), Move::Lines(1)];
        assert_eq!(counted, lines.map(Does::Scroll));
    }

    #[test]
    fn a_count_before_a_screen_is_that_many_and_before_half_a_screen_its_lines() {
        let mut modes = normal();
        let held = |with: char| key(KeyCode::Char(with), CONTROL);
        let paged = [letter('2'), held('f'), letter('3'), held('b'), held('b')];
        let halved = [letter('7'), held('d'), held('d'), letter('4'), held('u')];
        let mut counted = pressed(&mut modes, &paged);
        counted.extend(pressed(&mut modes, &halved));
        let screens = [Move::Screens(-2), Move::Screens(3), Move::Screens(1)];
        let along = [Move::Along(-7), HALF_ON, Move::Along(4)];
        assert_eq!(counted[..3], screens.map(Does::Scroll));
        assert_eq!(counted[3..], along.map(Does::Scroll));
        // The keys a screen is named by take a count as Ctrl+F and
        // Ctrl+B do.
        let [down, up] = [KeyCode::PageDown, KeyCode::PageUp].map(|code| key(code, NONE));
        let screens = [Move::Screens(-4), Move::Screens(5)];
        let named = pressed(&mut modes, &[letter('4'), down, letter('5'), up]);
        assert_eq!(named, screens.map(Does::Scroll));
    }

    #[test]
    fn a_pair_s_first_key_waits_for_its_second_as_long_as_he_likes() {
        let now = Instant::now();
        for (first, does) in [('g', Does::Scroll(Move::Top)), ('Z', Does::Leave)] {
            let mut modes = normal();
            assert_eq!(modes.take(&letter(first), TermMode::empty(), now), []);
            assert_eq!(noted(&modes), [""; 0], "a key waiting is said");
            let late = now + Duration::from_secs(60);
            assert_eq!(
                modes.take(&letter(first), TermMode::empty(), late),
                [does],
                "a second {first} a minute after the first wasn't the pair"
            );
        }
    }

    #[test]
    fn a_key_that_makes_no_pair_with_the_one_waiting_is_spent_with_it() {
        // Vim ends the pair at the figure and takes the figure with
        // it: the line he then goes down is one, not thirty-five.
        let mut modes = normal();
        let keys = [letter('3'), letter('g'), letter('5')];
        assert_eq!(pressed(&mut modes, &keys), []);
        assert_eq!(
            modes.note.as_deref().and_then(<[String]>::first),
            Some(&"g 5 not here".to_owned())
        );
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)],
            "a count ran on through a pair it had no part in"
        );
        // A key with work of its own does none of it after a g: `:`
        // types nothing there, though `g i` is a pair that does.
        for spent in ['w', 'j', ':', 'G', 'Z'] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[letter('g'), letter(spent)]), []);
            assert_eq!(modes.mode, Mode::Normal, "g {spent} left Normal");
            assert_eq!(
                pressed(&mut modes, &[letter('g')]),
                [],
                "g {spent} left a g waiting"
            );
        }
        // Escape ends the pair and says nothing.
        let mut modes = normal();
        pressed(&mut modes, &[letter('Z'), key(KeyCode::Esc, NONE)]);
        assert_eq!(modes.note, None);
        assert_eq!(pressed(&mut modes, &[letter('Z')]), []);
    }

    #[test]
    fn a_bracket_then_b_goes_to_the_next_cell_by_name_or_the_one_before() {
        let now = Instant::now();
        for (first, back) in [(']', false), ('[', true)] {
            let mut modes = normal();
            assert_eq!(modes.take(&letter(first), pi(), now), []);
            assert_eq!(noted(&modes), [""; 0], "{first} was said while it waits");
            // The bracket waits as long as he likes, as `g` does.
            let late = now + Duration::from_secs(60);
            let did = modes.take(&letter('b'), pi(), late);
            assert_eq!(did, [Does::Along { back, times: 1 }], "{first} b");
            assert_eq!(modes.mode, Mode::Normal);
            // Held, the b is nobody's: it's no word back on the cell
            // being opened.
            let held = late + Duration::from_millis(200);
            assert!(modes.still_held(&letter('b'), held), "b held was typed");
        }
    }

    #[test]
    fn a_bracket_pressed_again_goes_a_part_on_or_back_as_many_as_counted() {
        for (way, back) in [(']', false), ('[', true)] {
            let mut modes = normal();
            let did = pressed(&mut modes, &[letter(way), letter(way)]);
            assert_eq!(did, [Does::Part { back, times: 1 }], "{way} {way}");
            assert_eq!(modes.mode, Mode::Normal);
            assert_eq!(modes.note, None, "the pair done is still said");
            // A count before the bracket is the pair's, and neither
            // is said while it waits.
            let keys = [letter('1'), letter('2'), letter(way)];
            assert_eq!(pressed(&mut modes, &keys), []);
            assert_eq!(noted(&modes), [""; 0], "12{way} was said while it waits");
            let did = pressed(&mut modes, &[letter(way)]);
            assert_eq!(did, [Does::Part { back, times: 12 }], "12 {way} {way}");
            // And is spent with it: the next key has none.
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)],
                "a count ran on past the pair that took it"
            );
            // The pair with b goes that many buffers along, as his
            // editor's own pair does, and leaves none behind it.
            let keys = [letter('3'), letter(way), letter('b')];
            let third = [Does::Along { back, times: 3 }];
            assert_eq!(pressed(&mut modes, &keys), third, "3 {way} b");
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)],
                "a count ran on past the pair with b"
            );
            // Held with anything, the second bracket is no pair's.
            let held = key(KeyCode::Char(way), CONTROL);
            assert_eq!(pressed(&mut modes, &[letter(way), held]), []);
            assert_eq!(noted(&modes)[0], format!("{way} Ctrl+{way} not here"));
        }
    }

    #[test]
    fn capital_h_m_and_l_take_the_cursor_to_a_row_of_the_view_a_count_names() {
        for (big, row) in [('H', Put::Top), ('M', Put::Middle), ('L', Put::Bottom)] {
            let mut modes = normal();
            let onto = |count| [Does::Scroll(Move::Onto(row, count))];
            assert_eq!(pressed(&mut modes, &[letter(big)]), onto(1), "{big}");
            assert_eq!((&modes.mode, &modes.note), (&Mode::Normal, &None));
            let counted = [letter('1'), letter('2'), letter(big)];
            assert_eq!(pressed(&mut modes, &counted), onto(12), "12{big}");
            assert_eq!(
                pressed(&mut modes, &[letter(big)]),
                onto(1),
                "a count stayed"
            );
            // While he selects the key is the same, and ends nothing.
            pressed(&mut modes, &[letter('V')]);
            assert_eq!(
                pressed(&mut modes, &[letter(big)]),
                onto(1),
                "{big} selecting"
            );
            assert_eq!(modes.selects, Some(Span::Lines), "{big} ended it");
            // Held with Control it's another key, and none of these.
            let held = key(KeyCode::Char(big), CONTROL);
            assert_eq!(pressed(&mut modes, &[held]), [], "Ctrl+{big}");
        }
    }

    #[test]
    fn z_and_a_second_key_put_the_cursor_s_line_at_a_row_of_the_view() {
        for (second, row) in [('t', Put::Top), ('z', Put::Middle), ('b', Put::Bottom)] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[letter('z')]), []);
            assert_eq!(noted(&modes), [""; 0], "z was said while it waits");
            let put = [Does::Scroll(Move::Put(row))];
            assert_eq!(pressed(&mut modes, &[letter(second)]), put, "z {second}");
            assert_eq!((&modes.mode, &modes.note), (&Mode::Normal, &None));
            // The pair is over: the second key alone is its own again.
            let alone = pressed(&mut modes, &[letter(second)]);
            assert_ne!(alone, put, "{second} alone went on as z's second");
            // While he selects the pair is the same, and ends nothing.
            pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter('v')]);
            assert_eq!(pressed(&mut modes, &[letter('z'), letter(second)]), put);
            assert_eq!(modes.selects, Some(Span::Letters), "z {second} ended it");
        }
        // A key that's no second of z's is spent with it, and a
        // second held with anything is none.
        for spent in [letter('j'), letter('T'), key(KeyCode::Char('t'), CONTROL)] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[letter('z'), spent]), []);
            assert!(noted(&modes)[0].ends_with("not here"), "{:?}", modes.note);
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)],
                "z was left waiting"
            );
        }
    }

    #[test]
    fn a_count_before_z_and_a_second_key_puts_the_line_of_that_number_at_the_row() {
        for (second, row) in [('t', Put::Top), ('z', Put::Middle), ('b', Put::Bottom)] {
            // The count waits with z, neither said as his editor
            // says neither with its `showcmd` off, and is the line
            // the pair puts: the cursor goes to it, then the view
            // about it.
            let mut modes = normal();
            let counted = [letter('1'), letter('4'), letter('z')];
            assert_eq!(pressed(&mut modes, &counted), []);
            assert_eq!(noted(&modes), [""; 0], "14z was said while it waits");
            let put = Does::Scroll(Move::Put(row));
            let line = Does::Scroll(Move::Line(14));
            assert_eq!(pressed(&mut modes, &[letter(second)]), [line, put.clone()]);
            // The count is spent: the pair again puts the line the
            // cursor is on, and a key after it is counted by none.
            assert_eq!(pressed(&mut modes, &[letter('z'), letter(second)]), [put]);
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)]
            );
        }
        // A key that's no second of z's is spent with its count, and
        // Escape ends the count with the wait.
        for spent in [letter('j'), key(KeyCode::Esc, NONE)] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[letter('3'), letter('z'), spent]), []);
            assert_eq!(
                pressed(&mut modes, &[letter('z'), letter('t')]),
                [Does::Scroll(Move::Put(Put::Top))],
                "a count outlived the pair"
            );
        }
        // A fold's key takes no count: it does what it does bare.
        let mut modes = normal();
        let closes = pressed(&mut modes, &[letter('z'), letter('c')]);
        assert!(!closes.is_empty(), "z c did nothing");
        let counted = [letter('2'), letter('z'), letter('c')];
        assert_eq!(pressed(&mut modes, &counted), closes);
    }

    #[test]
    fn a_count_before_g_waits_with_it_and_one_before_the_capital_z_goes_with_it() {
        // One before g waits with it, neither said as his editor
        // says neither with its `showcmd` off, and names a line to
        // its pair with itself, as one before G does.
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter('4'), letter('g')]), []);
        assert_eq!(noted(&modes), [""; 0], "4 g was said while it waits");
        let line = |line: u32| [Does::Scroll(Move::Line(line))];
        assert_eq!(pressed(&mut modes, &[letter('g')]), line(4));
        let counted = [letter('1'), letter('2'), letter('G')];
        assert_eq!(pressed(&mut modes, &counted), line(12));
        // With none the two go to an end, and Escape ends a count
        // with the wait.
        let top = [Does::Scroll(Move::Top)];
        assert_eq!(pressed(&mut modes, &[letter('g'), letter('g')]), top);
        assert_eq!(
            pressed(&mut modes, &[letter('G')]),
            [Does::Scroll(Move::Bottom)]
        );
        pressed(
            &mut modes,
            &[letter('4'), letter('g'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(
            pressed(&mut modes, &[letter('g'), letter('g')]),
            top,
            "a count outlived Escape"
        );
        // No pair the capital Z begins takes a count here, and
        // nothing is said of the key waiting.
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter('4'), letter('Z')]), []);
        assert_eq!(noted(&modes), [""; 0], "4 Z was said while it waits");
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)],
            "a count ran on past Z"
        );
    }

    #[test]
    fn a_bracket_makes_a_pair_with_either_b_and_with_itself_alone() {
        for first in [']', '['] {
            // The small b goes one buffer along and the capital to
            // the end that way, as his editor's own pairs do.
            let back = first == '[';
            let mut modes = normal();
            assert_eq!(
                pressed(&mut modes, &[letter(first), letter('b')]),
                [Does::Along { back, times: 1 }]
            );
            assert_eq!(
                pressed(&mut modes, &[letter(first), letter('B')]),
                [Does::Edge { last: !back }]
            );
            assert_eq!(modes.note, None, "{first} B said something");
            // A key with work of its own does none of it after one,
            // the other bracket among them.
            let other = if first == ']' { '[' } else { ']' };
            for spent in ['w', 'j', 'i', ':', 'W', other, 'n'] {
                let mut modes = normal();
                assert_eq!(pressed(&mut modes, &[letter(first), letter(spent)]), []);
                assert_eq!(modes.mode, Mode::Normal, "{first} {spent} left Normal");
                let said = format!("{first} {spent} not here");
                assert_eq!(noted(&modes)[0], said);
                assert_eq!(
                    pressed(&mut modes, &[letter('b')]),
                    [Does::Go(Motion::WordBack, 1)],
                    "{first} {spent} left a bracket waiting"
                );
            }
            // A b held with anything is no pair's second.
            let mut modes = normal();
            let held = key(KeyCode::Char('b'), CONTROL);
            assert_eq!(pressed(&mut modes, &[letter(first), held]), []);
            assert_eq!(noted(&modes)[0], format!("{first} Ctrl+b not here"));
            let held = key(KeyCode::Char('B'), CONTROL | SHIFT);
            assert_eq!(pressed(&mut modes, &[letter(first), held]), []);
            assert!(noted(&modes)[0].ends_with("not here"), "{:?}", modes.note);
            // Escape ends the pair and says nothing.
            let mut modes = normal();
            pressed(&mut modes, &[letter(first), key(KeyCode::Esc, NONE)]);
            assert_eq!(modes.note, None);
            assert_eq!(
                pressed(&mut modes, &[letter('b')]),
                [Does::Go(Motion::WordBack, 1)]
            );
        }
    }

    #[test]
    fn colon_q_and_zz_close_the_window_and_escape_never_does() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[letter(':'), letter('q'), key(KeyCode::Enter, NONE)],
        );
        assert_eq!(did, [Does::Leave]);
        let mut modes = normal();
        assert_eq!(
            pressed(&mut modes, &[letter('Z'), letter('Z')]),
            [Does::Leave]
        );
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
    }

    /// What a search was asked as keys were pressed.
    fn sought(modes: &mut Modes, keys: &[Event]) -> Vec<Seek> {
        pressed(modes, keys)
            .into_iter()
            .map(|does| match does {
                Does::Seek(seek) => seek,
                other => panic!("a key on the search line did {other:?}"),
            })
            .collect()
    }

    #[test]
    fn slash_and_question_mark_seek_what_s_typed_at_each_key_and_return_keeps_it() {
        for (opens, back) in [('/', false), ('?', true)] {
            let tries = |said: &str| Seek::Tries {
                said: said.to_owned(),
                back,
            };
            let mut modes = normal();
            assert_eq!(sought(&mut modes, &[letter(opens)]), [tries("")]);
            assert_eq!(modes.note, None, "the search line said something");
            let typed = [letter('g'), letter('8'), key(KeyCode::Backspace, NONE)];
            assert_eq!(
                sought(&mut modes, &typed),
                [tries("g"), tries("g8"), tries("g")]
            );
            let typed = [letter('a'), letter(' '), letter('B')];
            sought(&mut modes, &typed);
            assert_eq!(
                sought(&mut modes, &[key(KeyCode::Char('w'), CONTROL)]),
                [tries("ga ")]
            );
            assert_eq!(
                sought(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]),
                [tries("")]
            );
            sought(&mut modes, &[letter('x')]);
            assert_eq!(
                sought(&mut modes, &[key(KeyCode::Enter, NONE)]),
                [Seek::Keeps {
                    said: "x".to_owned(),
                    back
                }]
            );
            assert_eq!(modes.mode, Mode::Normal);
        }
    }

    #[test]
    fn a_pattern_is_mended_where_the_caret_stands_and_sought_anew_only_once_changed() {
        let tries = |said: &str| Seek::Tries {
            said: said.to_owned(),
            back: false,
        };
        let mut modes = normal();
        let typed = [letter('/'), letter('g'), letter('t')];
        sought(&mut modes, &typed);
        // A key that moves in the pattern seeks nothing anew.
        assert_eq!(sought(&mut modes, &[key(KeyCode::Left, NONE)]), []);
        assert_eq!(modes.caret(), 1);
        assert_eq!(sought(&mut modes, &[letter('a')]), [tries("gat")]);
        // At its start a key that erases takes nothing, and a
        // pattern with something typed isn't given up by it.
        let erases = [key(KeyCode::Home, NONE), key(KeyCode::Backspace, NONE)];
        assert_eq!(sought(&mut modes, &erases), []);
        let (typed, back) = ("gat".to_owned(), false);
        assert_eq!(modes.mode, Mode::Search { typed, back });
        assert_eq!(modes.caret(), 0);
        // One opened anew has the caret at its end again.
        sought(
            &mut modes,
            &[key(KeyCode::Esc, NONE), letter('/'), letter('x')],
        );
        assert_eq!(modes.caret(), 1);
        // And so has a pattern he sought before, written whole.
        let recalls = [
            key(KeyCode::Backspace, NONE),
            letter('g'),
            key(KeyCode::Left, NONE),
            key(KeyCode::Up, NONE),
        ];
        assert_eq!(sought(&mut modes, &recalls).last(), Some(&tries("gat")));
        assert_eq!(modes.caret(), 3);
    }

    #[test]
    fn a_search_is_given_up_by_escape_ctrl_c_and_by_erasing_past_its_start() {
        let gives_up = [
            vec![letter('a'), key(KeyCode::Esc, NONE)],
            vec![letter('a'), key(KeyCode::Char('c'), CONTROL)],
            vec![key(KeyCode::Backspace, NONE)],
            vec![key(KeyCode::Char('h'), CONTROL)],
        ];
        for keys in gives_up {
            let mut modes = normal();
            pressed(&mut modes, &[letter('/')]);
            let did = sought(&mut modes, &keys);
            assert_eq!(did.last(), Some(&Seek::Drops), "{keys:?}");
            assert_eq!(modes.mode, Mode::Normal, "{keys:?}");
        }
    }

    #[test]
    fn n_and_capital_n_go_on_through_what_was_sought_as_many_times_as_counted() {
        let mut modes = normal();
        let again = |turned, times| [Seek::Again { turned, times }];
        assert_eq!(sought(&mut modes, &[letter('n')]), again(false, 1));
        assert_eq!(sought(&mut modes, &[letter('N')]), again(true, 1));
        assert_eq!(
            sought(&mut modes, &[letter('3'), letter('n')]),
            again(false, 3)
        );
        let noh: Vec<Event> = ":noh".chars().map(letter).collect();
        pressed(&mut modes, &noh);
        assert_eq!(
            sought(&mut modes, &[key(KeyCode::Enter, NONE)]),
            [Seek::Unlights]
        );
    }

    #[test]
    fn star_and_hash_seek_the_word_under_the_cursor_as_many_on_as_counted() {
        let mut modes = normal();
        let word = |back, times| [Seek::Word { back, times }];
        assert_eq!(sought(&mut modes, &[letter('*')]), word(false, 1));
        assert_eq!(sought(&mut modes, &[letter('#')]), word(true, 1));
        assert_eq!(
            sought(&mut modes, &[letter('4'), letter('*')]),
            word(false, 4)
        );
        // As a terminal says them, with Shift held.
        let shifted = key(KeyCode::Char('#'), KeyModifiers::SHIFT);
        assert_eq!(sought(&mut modes, &[letter('2'), shifted]), word(true, 2));
        // The count was spent with its key: the next has none.
        assert_eq!(sought(&mut modes, &[letter('*')]), word(false, 1));
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn g_before_e_goes_back_to_the_end_of_the_word_before_as_many_as_counted() {
        let mut modes = normal();
        let went = |motion, times| [Does::Go(motion, times)];
        let small = pressed(&mut modes, &[letter('g'), letter('e')]);
        assert_eq!(small, went(Motion::WordEndBack, 1));
        let big = pressed(&mut modes, &[letter('g'), key(KeyCode::Char('E'), SHIFT)]);
        assert_eq!(big, went(Motion::BigWordEndBack, 1));
        // A count before g waits with it and is that many words.
        let counted = [letter('4'), letter('g'), letter('e')];
        assert_eq!(pressed(&mut modes, &counted), went(Motion::WordEndBack, 4));
        // The pair and its count are spent: the key alone is its own.
        assert_eq!(
            pressed(&mut modes, &[letter('e')]),
            went(Motion::WordEnd, 1)
        );
        // While selecting the pair is Normal's, and the selection
        // stays for its end to follow the cursor.
        pressed(&mut modes, &[letter('v')]);
        let selecting = pressed(&mut modes, &[letter('g'), letter('e')]);
        assert_eq!(selecting, went(Motion::WordEndBack, 1));
        assert!(modes.selects().is_some(), "g e ended the selection");
    }

    #[test]
    fn g_a_asks_the_letter_under_the_cursor_whatever_was_counted_or_selected() {
        let mut modes = normal();
        let pair = [letter('g'), letter('a')];
        assert_eq!(pressed(&mut modes, &pair), [Does::Numbers], "g a alone");
        assert_eq!(noted(&modes), [""; 0], "the modes said something");
        // A count is spent on it, as his editor's is.
        let counted = [letter('3'), letter('g'), letter('a')];
        assert_eq!(pressed(&mut modes, &counted), [Does::Numbers], "3 g a");
        let down = pressed(&mut modes, &[letter('j')]);
        assert_eq!(down, [Does::Go(Motion::Down, 1)], "the count stayed");
        // Held with Control it's no second key of g's.
        let held = key(KeyCode::Char('a'), CONTROL);
        assert_eq!(pressed(&mut modes, &[letter('g'), held]), [], "g Ctrl+A");
        assert_eq!(noted(&modes), ["g Ctrl+a not here"], "what it says");
        // While selecting the pair is Normal's, and the selection
        // stays, as his editor's does.
        pressed(&mut modes, &[letter('v')]);
        assert_eq!(pressed(&mut modes, &pair), [Does::Numbers], "v g a");
        assert!(modes.selects().is_some(), "g a ended the selection");
    }

    #[test]
    fn g_before_star_or_hash_seeks_the_word_inside_longer_ones_too() {
        let mut modes = normal();
        let part = |back, times| [Seek::Part { back, times }];
        assert_eq!(
            sought(&mut modes, &[letter('g'), letter('*')]),
            part(false, 1)
        );
        assert_eq!(
            sought(&mut modes, &[letter('g'), letter('#')]),
            part(true, 1)
        );
        // A count before g waits with it and is that many matches.
        let counted = [letter('3'), letter('g'), letter('#')];
        assert_eq!(sought(&mut modes, &counted), part(true, 3));
        // The pair and its count are spent: the key alone is its own.
        let word = [Seek::Word {
            back: false,
            times: 1,
        }];
        assert_eq!(sought(&mut modes, &[letter('*')]), word);
        // Held with Control it's no second key of g's.
        let held = key(KeyCode::Char('*'), CONTROL);
        assert_eq!(pressed(&mut modes, &[letter('g'), held]), []);
        assert!(noted(&modes)[0].ends_with("not here"), "{:?}", modes.note);
        assert_eq!(modes.mode, Mode::Normal);
        // While selecting the pair is Normal's, and the selection
        // stays for its end to follow the match.
        pressed(&mut modes, &[letter('v')]);
        assert_eq!(
            sought(&mut modes, &[letter('g'), letter('*')]),
            part(false, 1)
        );
        assert!(modes.selects().is_some(), "g * ended the selection");
    }

    #[test]
    fn a_key_with_no_meaning_says_so_until_the_next() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('q')]);
        assert_eq!(noted(&modes), ["q does nothing", ":q closes"]);
        pressed(&mut modes, &[letter('K')]);
        assert_eq!(noted(&modes), ["K not here"], "what K says");
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(modes.note, None);
    }

    #[test]
    fn a_key_that_types_no_letter_is_said_by_the_name_the_key_map_spells_it_by() {
        // His journal of 2026-12-11 holds ten notes of "that key",
        // and nothing there says which keys he pressed.
        for (code, held, name) in [
            (KeyCode::Backspace, CONTROL, "Ctrl+Backspace"),
            (KeyCode::End, ALT, "Alt+End"),
            (KeyCode::Delete, SHIFT, "Shift+Delete"),
            (KeyCode::Insert, SHIFT, "Shift+Insert"),
            (KeyCode::BackTab, SHIFT, "Shift+Tab"),
            (KeyCode::BackTab, NONE, "Shift+Tab"),
            (KeyCode::F(5), NONE, "F5"),
            (KeyCode::Delete, ALT, "Alt+Delete"),
            (KeyCode::Char('x'), ALT, "Alt+x"),
            (KeyCode::Char('X'), CONTROL | SHIFT, "Ctrl+X"),
            (KeyCode::Backspace, ALT | SHIFT, "Alt+Shift+Backspace"),
        ] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[key(code, held)]), [], "{name}");
            assert_eq!(noted(&modes)[0], format!("{name} not here"));
        }
        // After the leader, and after a key that waits for its pair.
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), key(KeyCode::Backspace, NONE)]);
        assert_eq!(noted(&modes)[0], "Space Backspace not here");
        let mut modes = normal();
        pressed(&mut modes, &[letter('g'), key(KeyCode::Delete, NONE)]);
        assert_eq!(noted(&modes)[0], "g Delete not here");
        // A key no key map spells has no name to be said by.
        let mut modes = normal();
        pressed(&mut modes, &[key(KeyCode::CapsLock, NONE)]);
        assert_eq!(noted(&modes)[0], "that key not here");
    }

    #[test]
    fn a_paste_is_the_cell_s_only_while_the_keys_are() {
        let paste = Event::Paste("words".to_owned());
        let mut modes = Modes::default();
        assert_eq!(
            pressed(&mut modes, std::slice::from_ref(&paste)),
            [Does::Send(b"words".to_vec())]
        );
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[paste]), []);
    }
}
