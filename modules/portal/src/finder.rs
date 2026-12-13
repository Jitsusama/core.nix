//! The finder: a float over the cell that lists the node's cells as Joel
//! types, the chosen one's standing and its three lines beside it, and
//! says which he chose. It lists other things than every cell, each a
//! level in from the list that names them (`Lists`), as a folder is in
//! from the one that holds it in his file buffer, where `-` goes out a
//! level and Return goes in. It is laid as his Neovim's finder is
//! (docs/design.md, Neovim's finder is a float like the rest): on the
//! floats' shade with a step of it round the list and the preview, never
//! a line round it and nothing dimmed behind it, the prompt's mark in the
//! accent, a hairline under what's typed and the chosen row on the
//! selection's colour. The cell's own background shows on every side of
//! it, and a row of the cell stays between its foot and the portal's
//! line, which holds still.
//!
//! Long because where each thing is drawn is tested here beside it, a
//! size of window at a time.

use std::cmp::Reverse;

use crossterm::style::Color;
use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::layout::{cut, one_line, width, wrapped};
use terminal_kit::{Exit, Failure};

use crate::called::called;
use crate::cells::{self, Cell, Order, Standing, Waits};
use crate::frame::{Caret, Float, Frame, Looks, Shape, Style};
use crate::help;
use crate::line::{marked, standing_mark};
use crate::lines::{self, Line};
use crate::looks::Look;
use crate::looks::offers::Offer;
use crate::outline::Part;
use crate::quests::Quest;
use crate::receptors::Receptor;
use crate::talks::{Became, Talk};
use crate::theme::Theme;

mod side;

/// The squares of shade kept clear at each side of the float's words,
/// and the rows of it over and under them.
pub(crate) const STEP: (u16, u16) = (2, 1);
/// The squares of the cell left showing at each side of the float, and
/// the rows of it over and under.
pub(crate) const AROUND: (u16, u16) = (2, 1);
/// The rows the float's title, its prompt and its hairline take.
const HEAD: u16 = 3;
/// The fewest squares across the float's words, and the fewest rows of
/// list, that make a finder worth floating.
const LEAST: (u16, u16) = (26, 1);
/// The fewest squares across the float's words that hold the list and
/// the preview side by side.
const BESIDE: u16 = 100;
/// The fewest that hold a list of looks and a look's side by side. A
/// look's title is a sentence, and half a narrower float cut it short
/// (Joel, 2026-12-11, of `:Looks`: "most of the text is cut off"), so
/// under this the list has the float's whole width and the side
/// stands under it.
const BESIDE_A_LOOK: u16 = 200;
/// The squares of shade between a list and the preview beside it.
const GUTTER: u16 = 4;
/// The rows a preview takes: the cell's name, how it stands, a row of
/// shade, and its three lines.
const PREVIEW: u16 = 6;
/// The rows a preview takes under a list, a row of shade over it.
const UNDER: u16 = PREVIEW + 1;
/// The fewest rows of list a preview under it leaves.
const LISTED: u16 = 3;
/// The fewest squares a name is cut to before its address gives way.
const NAME: usize = 12;
/// The most squares of a cell's name a row keeps beside what the cell
/// asks, and the fewest of what it asks worth saying beside the name.
const ASKING: (usize, usize) = (24, 8);
/// The most squares of a row that the name of the cell a talk went to
/// takes, so his words keep the rest.
const TO: usize = 24;

/// What the finder lists: every cell, which it floats on, or another
/// thing a level in from the list that names them all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lists {
    /// Each thing the finder lists, a level out from every other.
    All,
    #[default]
    Cells,
    /// The cells that need Joel, each with what it asks.
    Needing,
    /// The cells he was in that have taken a turn since.
    Changed,
    /// The quests that have a cell, each a list of its cells.
    Quests,
    /// The cells of one quest, a level in from the quests.
    Quest,
    /// The receptors, each taking in what comes from outside.
    Receptors,
    /// What he said to cells from outside their windows.
    Said,
    /// The parts the screen of the cell shown falls into, each a row
    /// to go to it from.
    Outline,
    /// What every cell says of itself, under each cell: what a word
    /// typed is looked for across.
    Search,
    /// Every key the portal takes, under the place it works in, as
    /// `:help` answers in his editor.
    Keys,
    /// The cells he opened, each under the number it was given, as
    /// `:ls` lists his editor's buffers.
    Buffers,
    /// What cells point him at: a page, a pull request, a file.
    Looks,
    /// One look's answers, a level in from the looks.
    Look,
}

impl Lists {
    /// The lists a level in from the one that names them, in the order
    /// it names them.
    pub const WITHIN: [Self; 11] = [
        Self::Cells,
        Self::Needing,
        Self::Changed,
        Self::Quests,
        Self::Receptors,
        Self::Said,
        Self::Outline,
        Self::Search,
        Self::Keys,
        Self::Buffers,
        Self::Looks,
    ];

    /// What the float's title calls it, which is its row a level out.
    /// One quest's cells are titled by the quest's own name, where the
    /// float is given it.
    pub fn title(self) -> &'static str {
        match self {
            Self::All => "Ostiole",
            Self::Cells => "Cells",
            Self::Needing => "Needs you",
            Self::Changed => "Changed",
            Self::Quests => "Quests",
            Self::Quest => "Quest",
            Self::Receptors => "Receptors",
            Self::Said => "Said",
            Self::Outline => "Outline",
            Self::Search => "Search",
            Self::Keys => "Keys",
            Self::Buffers => "Buffers",
            Self::Looks => "Looks",
            Self::Look => "Look",
        }
    }

    /// The list a level out from it, where there's one: `-` goes there.
    pub fn parent(self) -> Option<Self> {
        match self {
            Self::All => None,
            Self::Cells
            | Self::Needing
            | Self::Changed
            | Self::Quests
            | Self::Receptors
            | Self::Said
            | Self::Outline
            | Self::Search
            | Self::Keys
            | Self::Buffers
            | Self::Looks => Some(Self::All),
            Self::Quest => Some(Self::Quests),
            Self::Look => Some(Self::Looks),
        }
    }

    /// What the preview says it holds, a level out.
    fn holds(self) -> &'static str {
        match self {
            Self::All => "what the finder lists",
            Self::Cells => "every cell, what needs you first, then the newest turn",
            Self::Needing => "the cells that wait on you, and what each asks",
            Self::Changed => "the cells you were in that took a turn since",
            Self::Quests => "each quest with a cell, marked as its worst stands",
            Self::Quest => "the cells of one quest",
            Self::Receptors => "what takes in from outside, and how much today",
            Self::Said => "what you said to cells from outside them, newest first",
            Self::Outline => "the parts of the screen of the cell shown, its boxes folded",
            Self::Search => "what each cell says, asks, did, murmured and was told",
            Self::Keys => "every key here, under where it works",
            Self::Buffers => "the cells you opened, by number: what :b and :bn go between",
            // Only a cell on another machine says a look to the
            // node today: one laid on this machine isn't listed.
            Self::Looks => "what cells point you at, newest first",
            Self::Look => "the answers of one look",
        }
    }

    /// What the float says where nothing is listed: that nothing
    /// answers what's typed, or that the list is empty with nothing
    /// typed, where an empty list says something of itself. The
    /// search across what the cells say holds `holds` rows in all,
    /// and `unread` is whether the node has yet to list what they say.
    fn none(self, typed: &str, holds: usize, unread: bool) -> &'static str {
        match self {
            Self::Needing if typed.trim().is_empty() => "no cell needs you",
            Self::Quests if typed.trim().is_empty() => "no cell says its quest",
            Self::Quest if typed.trim().is_empty() => "no cell works on it now",
            Self::Changed if typed.trim().is_empty() => "no cell you were in took a turn since",
            // A word over a quest's cells is looked for in what they
            // say too, which isn't known until the node lists it:
            // that none answers would say it had been read.
            Self::Quest if unread => "no cell goes by that; no lines have come",
            Self::Cells | Self::Needing | Self::Changed | Self::Quest => "no cell answers that",
            Self::Quests => "no quest answers that",
            Self::Receptors if typed.trim().is_empty() => "the node says no receptor",
            Self::Receptors => "no receptor answers that",
            // True as well of a node that hasn't answered yet, or
            // that keeps no such kind: it doesn't say the node holds
            // none, which he might take as a steer that never left.
            Self::Said if typed.trim().is_empty() => "nothing you said has come from the node",
            Self::Said => "nothing you said answers that",
            Self::Outline if typed.trim().is_empty() => "the cell shown has written nothing",
            Self::Outline => "no part of its screen answers that",
            // True as well of a node that hasn't listed them, which
            // is so said whatever is typed: no line is then known,
            // and that none answers would say some had been read.
            Self::Search if holds == 0 => "no cell's lines have come from the node",
            Self::Search => "no cell says that",
            Self::Keys => "no key answers that",
            Self::Buffers if typed.trim().is_empty() => "no buffer: Return on a cell makes one",
            Self::Buffers => "no buffer answers that",
            // True as well of a node that hasn't listed its sessions
            // yet: it doesn't say none points him at anything.
            Self::Looks if typed.trim().is_empty() => "no look has come from the node",
            Self::Looks => "no look answers that",
            Self::Look => "none of its answers goes by that",
            Self::All => "nothing answers that",
        }
    }
}

/// One row the finder found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Cell(Cell),
    /// A list a level in, and how many rows it holds.
    List(Lists, usize),
    /// A quest, a level in from which are its cells.
    Quest(Quest),
    /// A receptor, which has nothing a level in and nothing to open.
    Receptor(Receptor),
    /// Something he said, which opens the cell it went to.
    Said(Talk),
    /// A part of the screen of the cell shown, which Return goes to.
    Part(Part),
    /// Something a cell says of itself, under that cell's row, which
    /// opens the cell.
    Line(Line),
    /// A place keys work in, or a key under it, which is only read.
    Help(help::Row),
    /// Something a cell points him at, which is only said.
    Look(Look),
    /// What Return does with one look, a level in from it: opens
    /// it, or tells its session one of its choices.
    Offer(Offer),
}

impl Found {
    /// The cell the row is, or is a line of, where it's either.
    pub fn cell(&self) -> Option<&Cell> {
        match self {
            Self::Cell(cell) => Some(cell),
            Self::Line(line) => Some(&line.cell),
            Self::List(..)
            | Self::Quest(_)
            | Self::Receptor(_)
            | Self::Said(_)
            | Self::Part(_)
            | Self::Help(_)
            | Self::Look(_)
            | Self::Offer(_) => None,
        }
    }
}

/// A row a choice can follow as its list changes, by what tells it
/// from every other row of that list.
pub trait Keyed {
    fn key(&self) -> &str;

    /// Whether the row of `key` stood under this one, as what a cell
    /// says stands under its cell's row: where a choice falls to as
    /// its own row goes. No row of a flat list is over another.
    fn over(&self, _key: &str) -> bool {
        false
    }
}

impl Keyed for Cell {
    fn key(&self) -> &str {
        &self.address
    }
}

impl Keyed for Found {
    fn key(&self) -> &str {
        match self {
            Self::Cell(cell) => cell.key(),
            Self::List(lists, _) => lists.title(),
            Self::Quest(quest) => &quest.id,
            Self::Receptor(receptor) => &receptor.name,
            Self::Said(talk) => &talk.key,
            Self::Part(part) => &part.key,
            Self::Line(line) => &line.key,
            Self::Help(row) => &row.key,
            Self::Look(look) => &look.key,
            Self::Offer(offer) => offer.says(),
        }
    }

    fn over(&self, key: &str) -> bool {
        match self {
            Self::Cell(cell) => lines::under(key, &cell.address),
            _ => false,
        }
    }
}

/// The lists a level in that answer what's typed: each whose title
/// holds every word of it, whatever the case, in the order they're
/// named in, with how many rows `holds` says each has.
pub fn lists(typed: &str, holds: impl Fn(Lists) -> usize) -> Vec<Found> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    Lists::WITHIN
        .into_iter()
        .filter(|lists| {
            let title = lists.title().to_lowercase();
            words.iter().all(|word| title.contains(word))
        })
        .map(|lists| Found::List(lists, holds(lists)))
        .collect()
}

/// The cells that answer what's typed: each whose name or address holds
/// every word of it, whatever the case, in the order the list shows
/// (`place`): those that need Joel, then every other by the turn it
/// took last, with `order` saying when each last took a turn and
/// since when each that needs him has.
pub fn matching(all: &[Cell], typed: &str, order: &Order) -> Vec<Cell> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    let mut found: Vec<Cell> = all
        .iter()
        .filter(|cell| {
            let said = format!("{} {}", cell.name, cell.address).to_lowercase();
            words.iter().all(|word| said.contains(word))
        })
        .cloned()
        .collect();
    found.sort_by(|one, other| place(one, order).cmp(&place(other, order)));
    found
}

/// The cells Tab offers where a line names one: every cell by its
/// address, which is one word whatever its name holds, with its name
/// as what it is, in the order the list shows them with nothing typed,
/// so the first offered is the one the finder would rest on.
pub fn offered(all: &[Cell], order: &Order) -> Vec<(String, String)> {
    matching(all, "", order)
        .into_iter()
        .map(|cell| (cell.address, cell.name))
        .collect()
}

/// Where a cell is placed in the list: whether it doesn't need Joel,
/// whether it's dormant, whether it has no wait, since when it has
/// waited, when it last took a turn, newest first, and its name.
pub type Place<'a> = (
    bool,
    bool,
    bool,
    &'a str,
    Reverse<&'a str>,
    (String, &'a str),
);

/// A cell's place in the list. The cells that need Joel are first:
/// the one that has waited on him longest before the rest, and two
/// that began to wait together placed by name, so the list's first
/// row, Tab's first offer, the cell a bare portal opens and the cell
/// next goes to are one cell, and no turn taken moves it (the
/// design's word and Joel's steward's, 2026-12-08: "one order"). One
/// whose session says no time comes after all that do. Those, and
/// every cell that doesn't need him, go by the turn each took last,
/// the newest first, since the work Joel was at last is the work he
/// most often comes back for (Joel's steward, 2026-12-07: "newest
/// turn first"), and one that has said no turn comes after all that
/// have. How a cell stands places it no further, but that a dormant
/// one is after every one that isn't, being a cell put down: a stuck
/// cell he hadn't touched in hours was above one he was just in, and
/// the order read as none (Joel, 2026-12-09: "the ordering of things
/// doesn't make a lot of sense"). Only two that say the same
/// instant, or none, are placed by name, there being nothing else a
/// cell's record says to tell them by.
pub fn place<'a>(cell: &'a Cell, order: &'a Order) -> Place<'a> {
    let needs = cell.standing == Standing::NeedsYou;
    let since = order.waits.get(&cell.address).filter(|_| needs);
    let turned = match since {
        Some(_) => "",
        None => order.turns.get(&cell.address).map_or("", String::as_str),
    };
    (
        !needs,
        cell.standing == Standing::Dormant,
        since.is_none(),
        since.map_or("", String::as_str),
        Reverse(turned),
        by_name(cell),
    )
}

/// What the preview says in place of a cell's three lines until the
/// node has said its session, and again once the node gives it no
/// more: lines that were read are shown as they are now or not at
/// all, and room left blank would read as a cell that says none.
const UNSEEN: &str = "its lines aren't read yet";

/// What a row says of a wait that hasn't been read from the node yet,
/// so a cell that needs him never stands with nothing said of how
/// long.
const UNREAD: &str = "not read yet";

/// What each row of the list says of how long, by the cell's address,
/// so the order they are in explains itself (Joel's steward,
/// 2026-12-09: "each row says how long ago its cell's turn was"). A
/// cell that needs him says how long it has waited on him, as of
/// `now`, where its wait is read, and while the waits are `unread`
/// that it isn't yet; one whose session says no time says nothing
/// once it's read. Every other cell says how long ago it last took a
/// turn, which is what places it, and nothing where it has said none.
pub fn waited<'a>(
    found: impl IntoIterator<Item = &'a Cell>,
    order: &Order,
    unread: bool,
    now: i64,
) -> Vec<(String, String)> {
    found
        .into_iter()
        .filter_map(|cell| {
            let said = if cell.standing == Standing::NeedsYou {
                let since = order.waits.get(&cell.address);
                since
                    .and_then(|since| cells::waited(since, now))
                    .or_else(|| unread.then(|| UNREAD.to_owned()))
            } else {
                let turned = order.turns.get(&cell.address);
                turned.and_then(|turned| cells::waited(turned, now))
            };
            Some((cell.address.clone(), said?))
        })
        .collect()
}

/// A cell's place by its name, whatever its case, and then its
/// address: an order no turn taken changes.
pub fn by_name(cell: &Cell) -> (String, &str) {
    (cell.name.to_lowercase(), &cell.address)
}

/// A cell's place in the ring next goes round: among the cells that
/// need Joel, as the list places it (`place`), the one that has
/// waited longest first, but that those whose sessions say no time
/// go by name and not by the turns they took. A cell he answers takes
/// a turn, and by turns that one would then be first, so next would
/// start over at each answer and two cells that kept asking could
/// keep him from a third; a wait has no such trouble, since a cell
/// answered stops waiting and one that asks again has waited least.
/// A cell that doesn't need him has no wait read for it, so it is
/// placed as one that says no time.
pub fn round<'a>(cell: &'a Cell, waits: &'a Waits) -> (bool, &'a str, (String, &'a str)) {
    let since = waits.get(&cell.address);
    (
        since.is_none(),
        since.map_or("", String::as_str),
        by_name(cell),
    )
}

/// The cells that need Joel, in the ring's order (`round`). Next goes
/// through them in this order and the line names its chord while
/// one of them is left for it, so neither can say another set than
/// the other.
pub fn needing(held: &Held, waits: &Waits) -> Vec<Cell> {
    let mut needing = cells::needing(held);
    needing.sort_by(|one, other| round(one, waits).cmp(&round(other, waits)));
    needing
}

/// What a window opens on where no cell was asked for.
#[derive(Debug)]
pub struct Opening<Joins> {
    pub cell: Cell,
    /// What `joins` gave to join it.
    pub joins: Joins,
    /// Whether the finder floats over it, for him to choose from: it
    /// does over a cell that neither needs him nor is where he was.
    pub chooses: bool,
    /// The addresses of the cells passed over for it, which couldn't
    /// be joined: the window's line names no key to those.
    pub shut: Vec<String>,
}

/// The cell a window opens on where none was asked for, with what
/// `joins` gave to join it, and whether the finder floats over it. That
/// is the first cell that needs Joel, in the order the list shows.
/// Where none does it's the cell at `last`, the one he was in last,
/// with no finder over it, since he left from there; and where that
/// one is gone or none was kept, the first of any standing with the
/// finder over it, since nothing says that one is the cell he came
/// for. A cell `joins`
/// says can't be joined is passed over for the next, so a machine the
/// node says is out of reach keeps him from none of the cells listed
/// after its own. That is as far as it looks: a join the node gave
/// words for that fails once run ends the window as it would any, and
/// is picked again the next time.
///
/// # Errors
///
/// What `joins` itself failed with, as it does once the node isn't
/// answering, which ends the search there: every cell after would wait
/// as long to say the same. Not found, 66, where the node holds no
/// cell. Where it holds some and none can be joined, the code the first
/// was refused with, saying what was said of it.
pub fn opening<Joins>(
    all: &[Cell],
    order: &Order,
    last: Option<&str>,
    joins: impl Fn(&Cell) -> Result<Result<Joins, Failure>, Failure>,
) -> Result<Opening<Joins>, Failure> {
    let listed = matching(all, "", order);
    let mut refused = Vec::new();
    let mut shut = Vec::new();
    // The list has the cells that need him first. Among the rest the
    // one he was in last is tried before any other.
    let was = |cell: &&Cell| last == Some(cell.address.as_str());
    let needs = listed
        .iter()
        .take_while(|cell| cell.standing == Standing::NeedsYou)
        .count();
    let (needing, rest) = listed.split_at(needs);
    let tried = needing
        .iter()
        .chain(rest.iter().filter(was))
        .chain(rest.iter().filter(|cell| !was(cell)));
    for cell in tried {
        match joins(cell)? {
            Ok(joins) => {
                return Ok(Opening {
                    cell: cell.clone(),
                    joins,
                    chooses: cell.standing != Standing::NeedsYou && !was(&cell),
                    shut,
                });
            }
            Err(why) => {
                refused.push(why);
                shut.push(cell.address.clone());
            }
        }
    }
    // Every cell was refused, the first listed among them whenever it
    // was tried: its refusal is the one said, as the list would show.
    let first = listed
        .first()
        .and_then(|first| shut.iter().position(|shut| *shut == first.address))
        .map(|first| refused.swap_remove(first));
    let Some(first) = first else {
        return Err(
            Failure::new(Exit::NotFound, "the node holds no cell to open")
                .because(format!(
                    "with no cell named, {} opens the first that needs you",
                    called()
                ))
                .try_this("mycelium cells"),
        );
    };
    if listed.len() == 1 {
        // Its own failure names the one cell there is.
        return Err(first);
    }
    let said = first.why.map_or_else(
        || first.what.clone(),
        |why| format!("{}: {why}", first.what),
    );
    Err(Failure::new(
        first.exit,
        format!("none of the node's {} cells can be joined", listed.len()),
    )
    .because(format!("the first listed says why: {said}"))
    .try_this("mycelium cells"))
}

/// Which of the rows found is chosen. It follows its row as the node's
/// changes move the list, so nothing moves from under Joel's hand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    at: usize,
    key: Option<String>,
}

impl Choice {
    /// The key of the row the choice is at.
    pub fn keyed(&self, found: &[impl Keyed]) -> Option<String> {
        found.get(self.at).map(|row| row.key().to_owned())
    }

    /// Chooses the first found, as a list just typed into starts.
    pub fn first(&mut self, found: &[impl Keyed]) {
        self.at = 0;
        self.key = self.keyed(found);
    }

    /// Moves the choice by some rows, on where it's more than none, and
    /// stops at the list's ends.
    pub fn by(&mut self, rows: i32, found: &[impl Keyed]) {
        let last = found.len().saturating_sub(1);
        let moved = if rows < 0 {
            self.at
                .saturating_sub(usize::try_from(rows.unsigned_abs()).unwrap_or(usize::MAX))
        } else {
            self.at
                .saturating_add(usize::try_from(rows).unwrap_or(usize::MAX))
        };
        self.at = moved.min(last);
        self.key = self.keyed(found);
    }

    /// Moves the choice by some rows round the list's ends, as `n`
    /// goes round a buffer's, and says whether it went round one.
    pub fn round(&mut self, rows: i32, found: &[impl Keyed]) -> bool {
        let (Ok(all), Ok(at)) = (i64::try_from(found.len()), i64::try_from(self.at)) else {
            return false;
        };
        if all == 0 {
            return false;
        }
        let to = at + i64::from(rows);
        self.at = usize::try_from(to.rem_euclid(all)).unwrap_or(0);
        self.key = self.keyed(found);
        !(0..all).contains(&to)
    }

    /// Rests the choice on the row of a key, as a finder floated over
    /// a cell starts on that cell's address, and on the first found
    /// where the list holds no such row.
    pub fn rest_on(&mut self, key: &str, found: &[impl Keyed]) {
        self.at = 0;
        self.key = Some(key.to_owned());
        self.settle(found);
    }

    /// Keeps the choice on its row where the list changed under it.
    /// Where its own has gone it falls to the row that one stood
    /// under, as a line its cell says no more leaves it on that
    /// cell and on no other's, and else stays on the row it stood at.
    pub fn settle(&mut self, found: &[impl Keyed]) {
        let kept = self.key.as_ref().and_then(|key| {
            let own = found.iter().position(|row| row.key() == key);
            own.or_else(|| found.iter().position(|row| row.over(key)))
        });
        self.at = kept.unwrap_or_else(|| self.at.min(found.len().saturating_sub(1)));
        self.key = self.keyed(found);
    }

    /// The row chosen.
    pub fn at(&self) -> usize {
        self.at
    }

    /// What is chosen, where anything was found.
    pub fn row<'a, Row>(&self, found: &'a [Row]) -> Option<&'a Row> {
        found.get(self.at)
    }
}

/// Rows of the list lit besides the chosen one, from `first` to
/// `last`: the ones being selected, or the ones just copied, which
/// flash a moment as his editor flashes what it yanked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LitRows {
    pub first: usize,
    pub last: usize,
    pub copied: bool,
}

/// What the finder shows.
pub struct Shows<'a> {
    /// Which list it is, by which the float is titled.
    pub lists: Lists,
    /// The name of the quest whose cells it lists, or the title of
    /// the look whose answers it lists, where it lists one's.
    pub quest: Option<&'a str>,
    pub typed: &'a str,
    /// The rows that answer what's typed, in the list's order.
    pub found: &'a [Found],
    /// How many rows the list holds with nothing typed.
    pub all: usize,
    pub chosen: usize,
    /// The chosen cell's session as the node holds it, once it has said.
    pub seen: Option<&'a Value>,
    /// What each row says of how long its cell has waited on Joel, or
    /// how long ago it took a turn, by the cell's address (`waited`).
    pub waited: &'a [(String, String)],
    /// What each cell that needs him asks, by the cell's address,
    /// where the rows say it: in the list of those that do.
    pub asks: &'a [(String, String)],
    /// What `:ls` says before each buffer's name, its number and how
    /// it stands to the window, by the cell's address, where the rows
    /// say it: in the list of the buffers.
    pub numbered: &'a [(String, String)],
    /// Whether the node has yet to list what the cells say, which a
    /// word typed over a quest's cells is looked for in.
    pub unread: bool,
    /// The rows lit besides the chosen one, where any are.
    pub lit: Option<LitRows>,
    /// Whether the keys move the choice rather than type: the caret is
    /// then a block at the chosen row, as his editor's is on a line.
    pub moving: bool,
    /// The row of what the chosen look's side says that its first
    /// row shows, once he has paged it: none for its top (side.rs).
    pub side: usize,
}

/// Where the float lies, and what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Laid {
    float: Float,
    /// The squares across the list, and its rows.
    list: (u16, u16),
    /// Where the preview starts and how wide it is, where there's one.
    preview: Option<(u16, u16, u16)>,
}

/// Lays the float in a window of `columns` whose cell has `rows`: four
/// fifths of each, centred, with the cell showing on every side. A wide
/// float holds its preview beside its list and a narrow one under it; a
/// short one gives up its preview, then rows of its list, and none is
/// laid where not even one row of list would fit. What it `lists` says
/// how wide is wide: a list of looks takes twice the width to be laid
/// beside its preview.
fn laid(columns: u16, rows: u16, lists: Lists) -> Option<Laid> {
    let room = (
        columns.checked_sub(2 * (AROUND.0 + STEP.0))?,
        rows.checked_sub(2 * (AROUND.1 + STEP.1) + HEAD)?,
    );
    if room.0 < LEAST.0 || room.1 < LEAST.1 {
        return None;
    }
    let wanted = |all: u16| u16::try_from(u32::from(all) * 4 / 5).unwrap_or(all);
    let within = wanted(columns)
        .saturating_sub(2 * STEP.0)
        .clamp(LEAST.0, room.0);
    let inside = wanted(rows)
        .saturating_sub(2 * STEP.1 + HEAD)
        .clamp(LEAST.1, room.1);
    let across = within + 2 * STEP.0;
    let down = inside + 2 * STEP.1 + HEAD;
    let float = Float::centred(columns, rows, across, down);
    let Float { left, top, .. } = float;
    let first = left + STEP.0;
    // Beside the list a preview starts at the title's row, so it has
    // the head's rows and the list's to be said in.
    let beside = if matches!(lists, Lists::Looks | Lists::Look) {
        BESIDE_A_LOOK
    } else {
        BESIDE
    };
    let (list, preview) = if within >= beside && HEAD + inside >= PREVIEW {
        let list = (within - GUTTER) / 2;
        let from = first + list + GUTTER;
        (
            (list, inside),
            Some((from, top + STEP.1, within - list - GUTTER)),
        )
    } else if inside >= LISTED + UNDER {
        let list = inside - UNDER;
        (
            (within, list),
            Some((first, top + STEP.1 + HEAD + list + 1, within)),
        )
    } else {
        ((within, inside), None)
    };
    Some(Laid {
        float,
        list,
        preview,
    })
}

/// Whether a window of `columns` whose cell has `rows` has room for the
/// float at all.
pub fn fits(columns: u16, rows: u16) -> bool {
    laid(columns, rows, Lists::default()).is_some()
}

/// How many rows of list the float shows in such a window: a page of
/// it, by which the keys that scroll his editor move the choice, as
/// it is laid for what it `lists`.
#[must_use]
pub fn page(columns: u16, rows: u16, lists: Lists) -> u16 {
    laid(columns, rows, lists).map_or(0, |laid| laid.list.1)
}

/// Where the chosen row's side is drawn in a float laid so over a
/// list of `found` rows, where the float has one. A look's side may
/// take the rows a short list leaves empty under it, a row of shade
/// between them, and beside the list it has the float's rows already.
fn sided(laid: &Laid, found: usize) -> Option<side::Room> {
    let (from, row, across) = laid.preview?;
    let first = laid.float.left + STEP.0;
    let listed = laid.list.1;
    let found = u16::try_from(found).unwrap_or(u16::MAX);
    let prompt = laid.float.top + STEP.1 + 1;
    let under = prompt + 2 + found.clamp(1, listed) + 1;
    Some(side::Room {
        first: from,
        across,
        top: row,
        free: if from == first { under } else { row },
        end: laid.float.top + laid.float.down - STEP.1,
    })
}

/// The row a look's side begins at some `pages` on from the row
/// `from`, back where they're fewer than none, as the float is laid
/// in a window of `columns` whose cell has `rows`: the last page
/// stops with the side's last line on its last row, and a side that
/// holds all it says begins at its top. Nothing where `chosen`, of
/// a list of `found` rows, is no look, or the float has no side.
#[must_use]
pub fn paged(
    (columns, rows): (u16, u16),
    lists: Lists,
    (found, chosen): (usize, &Found),
    (from, pages): (usize, i32),
) -> Option<usize> {
    let at = sided(&laid(columns, rows, lists)?, found)?;
    let look = match chosen {
        Found::Look(look) => (look, side::On::Listed),
        Found::Offer(Offer { look, pick }) => (look, side::On::Within(*pick)),
        _ => return None,
    };
    Some(side::paged(at, look, from, pages))
}

/// A count as it's read, its thousands apart.
fn counted(count: usize) -> String {
    let figures = count.to_string();
    let mut said = String::new();
    for (at, figure) in figures.chars().enumerate() {
        if at > 0 && (figures.len() - at).is_multiple_of(3) {
            said.push(',');
        }
        said.push(figure);
    }
    said
}

/// The styles a float draws in, each on the floats' shade.
pub(crate) struct Inks {
    pub(crate) shade: Style,
    pub(crate) strong: Style,
    pub(crate) text: Style,
    pub(crate) muted: Style,
    rule: Style,
    pub(crate) accent: Style,
    /// The chosen row's ground, under its name and under its address,
    /// which is a hint and so drawn in text there, since muted words
    /// can't be read on the selection.
    pub(crate) chosen: Style,
    pub(crate) chosen_name: Style,
    /// A row just copied, for the moment his editor lights what it
    /// yanked: the chosen row's colours turned about, so the chosen
    /// row flashes too.
    copied: Style,
}

impl Inks {
    pub(crate) fn of(theme: &Theme) -> Self {
        let ground = theme.ink("sunken");
        let on = |role: &str| Style::inked(theme.ink(role)).on(ground);
        let selection = theme.ink("selection");
        // A terminal with no theme has no selection's colour to draw,
        // so the chosen row is turned about instead.
        let chosen = if selection == Color::Reset {
            on("text").looking(Looks::INVERSE)
        } else {
            Style::inked(theme.ink("text")).on(selection)
        };
        let chosen_name = if selection == Color::Reset {
            chosen.looking(Looks::BOLD)
        } else {
            Style::inked(theme.ink("strong")).on(selection)
        };
        Self {
            shade: on("text"),
            strong: on("strong").looking(Looks::BOLD),
            text: on("text"),
            muted: on("muted"),
            rule: on("rule"),
            accent: on("accent"),
            chosen,
            chosen_name,
            // With no theme the chosen row is turned about already,
            // and a row copied is that dimmed, which no other row is.
            copied: if selection == Color::Reset {
                chosen.looking(Looks::DIM)
            } else {
                chosen.looking(Looks::INVERSE)
            },
        }
    }
}

/// Draws the float over the cell's `rows` rows of the frame, and says
/// where its caret stands; nothing where the window has no room for it.
pub fn draw(frame: &mut Frame, rows: u16, shows: &Shows, theme: &Theme) -> Option<Caret> {
    let laid = laid(frame.columns, rows, shows.lists)?;
    let inks = Inks::of(theme);
    frame.shade(laid.float, inks.shade);
    let first = laid.float.left + STEP.0;
    let title = laid.float.top + STEP.1;
    let (across, listed) = laid.list;
    let count = format!("{} of {}", counted(shows.found.len()), counted(shows.all));
    let counted = u16::try_from(width(&count)).unwrap_or(u16::MAX);
    // A quest's name is as long as its cells make it, so it's cut to
    // leave the count after it its squares; a list's own title is short.
    let quest = shows
        .quest
        .filter(|_| matches!(shows.lists, Lists::Quest | Lists::Look));
    let room = across.saturating_sub(counted + 2);
    let named = quest.map_or_else(
        || cut(shows.lists.title(), usize::from(across)),
        |name| cut(name, usize::from(room)),
    );
    let titled = frame.write(first, title, &named, inks.strong, across);
    if counted + titled + 2 <= across {
        frame.write(first + across - counted, title, &count, inks.muted, counted);
    }
    let prompt = title + 1;
    let mark = theme.mark(&["cursor"]);
    let marked_to = if mark.is_empty() {
        0
    } else {
        frame.write(first, prompt, mark, inks.accent, across) + 1
    };
    let typed = one_line(shows.typed);
    let room = across.saturating_sub(marked_to + 1);
    // What's typed is shown from its end, where the caret is, when it
    // is longer than the prompt.
    let end = tail(&typed, usize::from(room));
    let wrote = frame.write(first + marked_to, prompt, end, inks.text, room);
    frame.write(
        first,
        prompt + 1,
        &"\u{2500}".repeat(usize::from(across)),
        inks.rule,
        across,
    );
    list(
        frame,
        (first, prompt + 2),
        (across, listed),
        shows,
        theme,
        &inks,
    );
    if let Some(room) = sided(&laid, shows.found.len()) {
        preview(frame, room, shows, theme, &inks);
    }
    if shows.moving {
        // The block stands a square before the chosen row's words, on
        // the row's own colour, so it hides no mark of the cell's.
        let down = shows.chosen % usize::from(listed.max(1));
        return Some(Caret {
            column: first - 1,
            row: prompt + 2 + u16::try_from(down).unwrap_or(0),
            shape: Shape::Block,
            blinks: false,
        });
    }
    Some(Caret {
        column: first + marked_to + wrote,
        row: prompt,
        shape: Shape::Bar,
        blinks: false,
    })
}

/// Says at the end of the prompt's row of the float `draw` drew how
/// many cells what's typed wasn't looked for in, `cells` of them,
/// each with no log on this machine and no answer from the node
/// (far.rs): quietly, since it is no row to choose, in fewer words
/// where the row is narrow, and not at all where what's typed leaves
/// it no room, which is never cut for it.
pub fn unsearched(frame: &mut Frame, rows: u16, shows: &Shows, cells: usize, theme: &Theme) {
    let Some(laid) = laid(frame.columns, rows, shows.lists).filter(|_| cells > 0) else {
        return;
    };
    let across = usize::from(laid.list.0);
    // What's typed keeps its mark, its own squares and two after.
    let mark = width(theme.mark(&["cursor"]));
    let taken = mark + usize::from(mark > 0) + width(&one_line(shows.typed)) + 2;
    let whole = if cells == 1 {
        "1 cell on another machine not searched".to_owned()
    } else {
        format!("{} cells on other machines not searched", counted(cells))
    };
    let brief = format!("{} not searched", counted(cells));
    let fits = |said: &String| taken + width(said) <= across;
    let Some(said) = [whole, brief].into_iter().find(fits) else {
        return;
    };
    let before = u16::try_from(across - width(&said)).unwrap_or(0);
    let (first, prompt) = (laid.float.left + STEP.0, laid.float.top + STEP.1 + 1);
    let muted = Inks::of(theme).muted;
    frame.write(first + before, prompt, &said, muted, laid.list.0);
}

/// The end of some words that fits `room` squares.
fn tail(words: &str, room: usize) -> &str {
    let mut from = words.len();
    let mut taken = 0;
    for (at, character) in words.char_indices().rev() {
        taken += width(character.encode_utf8(&mut [0; 4]));
        if taken > room {
            break;
        }
        from = at;
    }
    &words[from..]
}

/// What a row of the list says.
struct Row<'a> {
    /// How it stands, where it's a cell, which its mark says.
    standing: Option<Standing>,
    name: &'a str,
    /// What the row's end says of it: a cell's address, and how many
    /// rows a list holds.
    hint: String,
    /// How long it has waited on Joel, or how long ago it took a
    /// turn, and what it asks, where the float was given them for it.
    waited: Option<&'a str>,
    asks: Option<&'a str>,
    /// Its number among his buffers and how it stands to the window,
    /// where the float was given them for it.
    numbered: Option<&'a str>,
}

/// Writes what `:ls` says before a buffer's name at a square of a
/// row, set in so every row's number ends in the one column as his
/// editor's do, and gives how far along the name starts for it: a
/// square past the widest any row says.
fn numbers(frame: &mut Frame, at: (u16, u16), says: &str, shows: &Shows, style: Style) -> u16 {
    let widest = shows.numbered.iter().map(|(_, says)| width(says)).max();
    let widest = widest.unwrap_or(0);
    let across = |squares: usize| u16::try_from(squares).unwrap_or(u16::MAX);
    let set_in = across(widest.saturating_sub(width(says)));
    frame.write(at.0 + set_in, at.1, says, style, across(width(says)));
    across(widest) + 1
}

/// How something found stands, where it stands some way, what its row
/// is called and what the row's end says of it.
fn worded(found: &Found) -> (Option<Standing>, &str, String) {
    match found {
        // An address is a word from outside, as a name is.
        Found::Cell(cell) => {
            let address = one_line(&cell.address).into_owned();
            (Some(cell.standing), &cell.name, address)
        }
        Found::List(lists, holds) => (None, lists.title(), counted(*holds)),
        Found::Quest(quest) => {
            let holds = counted(quest.cells.len());
            (Some(quest.worst()), &quest.name, holds)
        }
        Found::Receptor(receptor) => {
            let stands = receptor.state.stands();
            (Some(stands), &receptor.name, receptor.brought())
        }
        // His words are the row, and at its end the cell they went to.
        Found::Said(talk) => (Some(talk.became.stands()), &talk.words, cut(&talk.to, TO)),
        // A part is a line of his buffer: its first line, after what
        // Vim says of a closed fold where it's one, and no more.
        // And a line a cell says is its words, set in under its
        // cell's row, which says the address they would end in.
        Found::Part(Part { says, .. }) | Found::Line(Line { says, .. }) => {
            (None, says, String::new())
        }
        // A place ends in how many keys are listed under it, as a
        // list does in how many rows it holds.
        Found::Help(row) => {
            let holds = row.pressed.is_none().then(|| counted(row.holds));
            (None, &row.says, holds.unwrap_or_default())
        }
        // A look waits on him as a cell that needs him does. Its
        // row is its title, which keeps the squares the name of the
        // cell that points him at it took: the side says that whole.
        Found::Look(look) => (Some(Standing::NeedsYou), &look.title, String::new()),
        // What follows an answer is said beside it, in the side.
        Found::Offer(offer) => (None, offer.says(), String::new()),
    }
}

/// What the row of something found says.
fn row<'a>(found: &'a Found, shows: &Shows<'a>) -> Row<'a> {
    let said = |of: &'a [(String, String)], address: &str| {
        of.iter()
            .find(|(at, _)| at == address)
            .map(|(_, said)| said.as_str())
    };
    let (standing, name, hint) = worded(found);
    let (waited, asks) = match found {
        Found::Cell(cell) => {
            let address = &cell.address;
            (said(shows.waited, address), said(shows.asks, address))
        }
        // How long ago he said them stands before the cell they
        // went to.
        Found::Said(talk) => (Some(talk.ago.as_str()).filter(|ago| !ago.is_empty()), None),
        // As how long a look has waited ends its row.
        Found::Look(look) => (Some(look.ago.as_str()).filter(|ago| !ago.is_empty()), None),
        _ => (None, None),
    };
    let numbered = match found {
        Found::Cell(cell) => said(shows.numbered, &cell.address),
        _ => None,
    };
    Row {
        standing,
        name,
        hint,
        waited,
        asks,
        numbered,
    }
}

/// A row as it reads, for his clipboard: what it's called, set in as
/// its row is, and after two spaces what its end says of it, a cell's
/// address or how many a list holds. How long a cell has waited and
/// what it asks are of the moment, and left out. It's one line,
/// whatever its words hold.
pub fn reads(found: &Found) -> String {
    let (_, name, hint) = worded(found);
    // A look is copied for what it points at, which is what he
    // takes elsewhere: the cell that wants it is of the moment.
    let hint = match found {
        Found::Look(look) => look.target.clone(),
        _ => hint,
    };
    let read = format!("{}  {hint}", one_line(name));
    read.trim_end().to_owned()
}

/// Draws the page of the list the chosen row is on: each cell's mark in
/// its standing's colour, its name, and at the row's end how long it
/// has waited on Joel, where it needs him, or how long ago it took a
/// turn, where it doesn't, and its address. A row too
/// narrow for all of them gives up its address first, which the
/// preview says too, and then the wait: so words of a wait too wide
/// to leave the name twelve squares are left out and the address
/// stands, where it fits, as "not read yet" is in a list of thirty
/// squares, which the window's line still says. Where the float was
/// given what the cells ask, each name is cut to make room and what
/// its cell asks follows it, every row's from one column, the address
/// standing only where the whole of it is said; a row with no room
/// for eight squares of it says the name alone. Where the float was
/// given the buffers' numbers, each stands before its cell's name
/// with how the buffer stands to the window, as `:ls` writes them.
/// A list a level in is a row of its title and how many rows it
/// holds.
fn list(
    frame: &mut Frame,
    (first, top): (u16, u16),
    (across, rows): (u16, u16),
    shows: &Shows,
    theme: &Theme,
    inks: &Inks,
) {
    if shows.found.is_empty() {
        let none = shows.lists.none(shows.typed, shows.all, shows.unread);
        frame.write(first, top, none, inks.muted, across);
        return;
    }
    let page = usize::from(rows.max(1));
    let from = shows.chosen / page * page;
    let cells = shows.found.iter().filter_map(Found::cell);
    let longest = cells.map(|cell| width(&cell.name)).max();
    let brief = longest.unwrap_or(0).min(ASKING.0);
    for (row, (at, found)) in (top..top + rows).zip(shows.found.iter().enumerate().skip(from)) {
        let lit = shows.lit.filter(|lit| (lit.first..=lit.last).contains(&at));
        let chosen = at == shows.chosen || lit.is_some();
        let (name, hint, ground) = if lit.is_some_and(|lit| lit.copied) {
            (inks.copied, inks.copied, inks.copied)
        } else if chosen {
            (inks.chosen_name, inks.chosen, inks.chosen)
        } else {
            (inks.text, inks.muted, inks.shade)
        };
        if chosen {
            // The chosen row's colour runs a square past its words at
            // each side, inside the step of shade.
            frame.fill(first - 1, row, across + 2, ground);
        }
        let mut said = self::row(found, shows);
        // A line at a page's head stands under no row of its cell's,
        // which is on the page before: it ends in the address that
        // row would.
        if at == from
            && let Found::Line(line) = found
        {
            said.hint.clone_from(&line.cell.address);
        }
        // And a key there stands under no row of its place's: it
        // ends in where it works.
        if at == from
            && let Found::Help(key) = found
            && key.pressed.is_some()
        {
            said.hint.clone_from(&key.place);
        }
        let mark = said
            .standing
            .map(standing_mark)
            .and_then(|(marks, role)| marked(theme, marks, role));
        let mut at = first;
        if let Some((mark, style)) = mark {
            // A mark keeps its colour on the chosen row's ground.
            let style = Style {
                ground: ground.ground,
                looks: ground.looks,
                ..style
            };
            at += frame.write(at, row, &mark, style, across);
        }
        if let Some(numbered) = said.numbered {
            // As `:ls` has it, before the name and a square off it.
            at += numbers(frame, (at, row), numbered, shows, hint);
        }
        let room = usize::from((first + across).saturating_sub(at));
        let wide = width(&said.hint);
        let waited = said
            .waited
            .filter(|waited| room >= NAME + 2 + width(waited));
        let mut named = room - waited.map_or(0, |waited| 2 + width(waited));
        // What a cell asks is a word from outside, as its name is.
        let asks = said.asks.map(one_line);
        let asks = asks.filter(|asks| !asks.trim().is_empty() && named >= brief + 2 + ASKING.1);
        // A row that says what its cell asks says the whole of it
        // before its address, which the preview says too.
        let least = asks.as_ref().map_or(NAME, |asks| brief + 2 + width(asks));
        let mut end = first + across;
        // A row with no hint keeps the squares one would end it in.
        if wide > 0 && named >= least + 2 + wide {
            end -= u16::try_from(wide).unwrap_or(across);
            frame.write(end, row, &said.hint, hint, across);
            named -= wide + 2;
            end -= 2;
        }
        if let Some(waited) = waited {
            let from = end - u16::try_from(width(waited)).unwrap_or(0);
            frame.write(from, row, waited, hint, across);
        }
        let kept = if asks.is_some() { brief } else { named };
        let squares = |room: usize| u16::try_from(room).unwrap_or(across);
        // A name set in keeps its inset where it's cut, which a cut
        // at a word would drop: a long line stays under its cell.
        let words = said.name.trim_start_matches(' ');
        let inset = said.name.len() - words.len();
        let within = kept.saturating_sub(inset);
        let set = at + squares(inset);
        frame.write(set, row, &cut(words, within), name, squares(within));
        if let Some(asks) = asks {
            let room = named - brief - 2;
            let from = at + squares(brief + 2);
            frame.write(from, row, &cut(&asks, room), hint, squares(room));
        }
    }
}

/// Draws the chosen cell beside the list or under it: its name, how it
/// stands and its address, then the three lines it keeps above its
/// prompt, each where its session says one, or that they aren't read
/// where the node hasn't said its session. A line of a cell's is said
/// under that cell's name and standing, whole. A list a level in is
/// said by its title and what it holds. A look is said whole, in as
/// many of `at`'s rows as it takes (side.rs); every other in six.
fn preview(frame: &mut Frame, at: side::Room, shows: &Shows, theme: &Theme, inks: &Inks) {
    let side::Room {
        first, top, across, ..
    } = at;
    let room = usize::from(across);
    let cell = match shows.found.get(shows.chosen) {
        Some(Found::Cell(cell)) => cell,
        // A line is said under its cell, as the cell's own row is.
        Some(Found::Line(line)) => &line.cell,
        Some(Found::List(lists, _)) => {
            frame.write(first, top, lists.title(), inks.strong, across);
            let holds = cut(lists.holds(), room);
            frame.write(first, top + 1, &holds, inks.muted, across);
            return;
        }
        Some(Found::Quest(quest)) => {
            // A quest is said as a cell is, by its worst cell's
            // standing and its id, and then by the first cells it
            // holds, as a folder's preview is what's in it.
            frame.write(first, top, &cut(&quest.name, room), inks.strong, across);
            let stood = (quest.worst(), quest.worst().word(), quest.id.as_str());
            stands(frame, (first, top + 1), across, stood, theme, inks);
            for (row, cell) in (top + 3..top + PREVIEW).zip(&quest.cells) {
                let at = first + mark(frame, (first, row), across, cell.standing, theme, inks);
                let room = first + across - at;
                frame.write(
                    at,
                    row,
                    &cut(&cell.name, usize::from(room)),
                    inks.text,
                    room,
                );
            }
            return;
        }
        Some(Found::Receptor(receptor)) => {
            sensed(frame, (first, top), across, receptor, theme, inks);
            return;
        }
        Some(Found::Said(talk)) => {
            spoken(frame, (first, top), across, talk, theme, inks);
            return;
        }
        Some(Found::Part(part)) => {
            // A part is said by its own lines, from the one Return
            // goes to: its first, or the first to hold what's typed.
            let lines = part.lines.iter().skip(part.from(shows.typed));
            for (row, (_, line)) in (top..top + PREVIEW).zip(lines) {
                frame.write(first, row, &cut(line, room), inks.text, across);
            }
            return;
        }
        Some(Found::Help(row)) => {
            keyed(frame, (first, top), across, row, inks);
            return;
        }
        Some(Found::Look(look)) => {
            side::pointed(frame, at, (look, side::On::Listed, shows.side), theme, inks);
            return;
        }
        // A look's own list is of that look: its side stays, but
        // for what Return does on the row he is on.
        Some(Found::Offer(Offer { look, pick })) => {
            let on = side::On::Within(*pick);
            side::pointed(frame, at, (look, on, shows.side), theme, inks);
            return;
        }
        None => return,
    };
    frame.write(first, top, &cut(&cell.name, room), inks.strong, across);
    let stood = (cell.standing, cell.standing.word(), cell.address.as_str());
    stands(frame, (first, top + 1), across, stood, theme, inks);
    let mut row = top + 3;
    // A line is said whole, where its row had room for its start
    // alone: its cell's other lines are the rows beside it.
    if let Some(Found::Line(line)) = shows.found.get(shows.chosen) {
        let (called, words) = line.parts();
        // A name the node gave may be any length: it keeps to half
        // the preview, so its words have the rest.
        let called = cut(called, usize::from(across / 2));
        let at = first + frame.write(first, row, &called, inks.muted, across) + 2;
        let room = (first + across).saturating_sub(at);
        whole(frame, (at, row, top + PREVIEW), room, words, inks);
        return;
    }
    let Some(said) = shows.seen.map(|seen| &seen["presence"]["strip"]) else {
        frame.write(first, row, &cut(UNSEEN, room), inks.muted, across);
        return;
    };
    // Each line's words start at one column, a gap past the longest of
    // their names.
    let names = lines::KEPT.iter().map(|(_, name)| width(name));
    let names = names.max().unwrap_or(0);
    let from = first + u16::try_from(names).unwrap_or(0) + 2;
    for (field, name) in lines::KEPT {
        let Some(words) = said[field]["text"].as_str() else {
            continue;
        };
        frame.write(first, row, name, inks.muted, across);
        let room = first + across - from;
        frame.write(from, row, &cut(words, usize::from(room)), inks.text, room);
        row += 1;
    }
}

/// Writes a standing's mark on the float's shade, and says how many
/// squares it took.
fn mark(
    frame: &mut Frame,
    (at, row): (u16, u16),
    across: u16,
    standing: Standing,
    theme: &Theme,
    inks: &Inks,
) -> u16 {
    let (names, role) = standing_mark(standing);
    marked(theme, names, role).map_or(0, |(mark, style)| {
        frame.write(at, row, &mark, style.on(inks.shade.ground), across)
    })
}

/// Draws a receptor's preview: its name, how it stands and the machine
/// it runs on, then on the preview's three lines what it brought in
/// today and this hour and how much is wanted of it, in the words the
/// node's own list of cells says them. They are counts alone: a
/// receptor's record holds nothing of what it read.
fn sensed(
    frame: &mut Frame,
    (first, top): (u16, u16),
    across: u16,
    receptor: &Receptor,
    theme: &Theme,
    inks: &Inks,
) {
    let room = usize::from(across);
    frame.write(first, top, &cut(&receptor.name, room), inks.strong, across);
    let state = receptor.state;
    let stood = (state.stands(), state.word(), receptor.machine.as_str());
    stands(frame, (first, top + 1), across, stood, theme, inks);
    let counts = receptor.counts.map(|counts| {
        let today = format!("{}, {} to you", counts.today, counts.addressed);
        [("today", today), ("this hour", counts.hour.to_string())]
    });
    let wanted = receptor.wanted_by().map(|wanted| ("wanted", wanted));
    let lines = counts.into_iter().flatten().chain(wanted);
    // Each count starts at one column, a gap past the longest name.
    let from = first + 11;
    for (row, (name, count)) in (top + 3..top + PREVIEW).zip(lines) {
        frame.write(first, row, name, inks.muted, across);
        frame.write(
            from,
            row,
            &count,
            inks.text,
            (first + across).saturating_sub(from),
        );
    }
}

/// Draws the preview of something he said: the cell it went to, what
/// became of it and that cell's address, then his words whole on the
/// preview's three lines, where the row had room for their start
/// alone; words longer than three lines are cut at the third's end.
/// One that failed says why on the first of them.
fn spoken(
    frame: &mut Frame,
    (first, top): (u16, u16),
    across: u16,
    talk: &Talk,
    theme: &Theme,
    inks: &Inks,
) {
    let room = usize::from(across);
    frame.write(first, top, &cut(&talk.to, room), inks.strong, across);
    let became = talk.became;
    let stood = (became.stands(), became.word(), talk.address.as_str());
    stands(frame, (first, top + 1), across, stood, theme, inks);
    let mut row = top + 3;
    if became == Became::Failed && !talk.why.is_empty() {
        frame.write(first, row, &cut(&talk.why, room), inks.muted, across);
        row += 1;
    }
    whole(
        frame,
        (first, row, top + PREVIEW),
        across,
        &talk.words,
        inks,
    );
}

/// Draws the preview of a row of the key list. A key is said by its
/// chord, where it works and, whole, what it does, which its row may
/// have had room for the start of alone; a place by its words and
/// how many keys are listed under it.
fn keyed(frame: &mut Frame, (first, top): (u16, u16), across: u16, row: &help::Row, inks: &Inks) {
    let room = usize::from(across);
    let Some((chord, does)) = &row.pressed else {
        frame.write(first, top, &cut(&row.says, room), inks.strong, across);
        let keys = if row.holds == 1 { "key" } else { "keys" };
        let holds = format!("{} {keys}", counted(row.holds));
        frame.write(first, top + 1, &holds, inks.muted, across);
        return;
    };
    frame.write(first, top, &cut(chord, room), inks.strong, across);
    frame.write(first, top + 1, &cut(&row.place, room), inks.muted, across);
    whole(frame, (first, top + 3, top + PREVIEW), across, does, inks);
}

/// Writes words whole from the square `at` of `row`, on that row and
/// those under it as far as the one before `end`, each `across`
/// squares: words longer than those rows are cut at the last's end.
fn whole(
    frame: &mut Frame,
    (at, row, end): (u16, u16, u16),
    across: u16,
    words: &str,
    inks: &Inks,
) {
    let room = usize::from(across);
    let lines = wrapped(words, room.max(1));
    for (row, (nth, line)) in (row..end).zip(lines.iter().enumerate()) {
        // The last row holds as much of what's left as fits it.
        let rest = lines[nth..].join(" ");
        let said = if row + 1 == end {
            cut(&rest, room)
        } else {
            line.clone()
        };
        frame.write(at, row, &said, inks.text, across);
    }
}

/// Writes the preview's second row: how what's chosen stands, by its
/// mark and in a word, and after them what names it on the mesh, or
/// the machine a receptor runs on.
fn stands(
    frame: &mut Frame,
    (first, row): (u16, u16),
    across: u16,
    (standing, word, named): (Standing, &str, &str),
    theme: &Theme,
    inks: &Inks,
) {
    let mut at = first + mark(frame, (first, row), across, standing, theme, inks);
    if !word.is_empty() {
        at += frame.write(at, row, word, inks.text, first + across - at);
        let separator = format!(" {} ", theme.mark(&["separator"]));
        at += frame.write(at, row, &separator, inks.muted, first + across - at);
    }
    // An address or an id is a word from outside, as a name is.
    frame.write(at, row, &one_line(named), inks.muted, first + across - at);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::cells::Turns;
    use crate::receptors::{Counts, State};

    fn cell(address: &str, name: &str, standing: Standing) -> Cell {
        Cell {
            address: address.to_owned(),
            name: name.to_owned(),
            session: format!("id-{address}"),
            standing,
            quest: String::new(),
        }
    }

    fn some() -> Vec<Cell> {
        vec![
            cell("GATE01", "Gate on a Room", Standing::Moving),
            cell("MIRROR", "The Mirror Builds", Standing::NeedsYou),
            cell("ROOMS1", "Rooms Link to Rooms", Standing::Stuck),
            cell("ROOMS2", "Keys for Rooms", Standing::NeedsYou),
            cell("OLDONE", "An Old Room", Standing::Dormant),
        ]
    }

    /// The cells of `some` that answer what's typed, none of them
    /// having said a turn.
    fn answering(typed: &str) -> Vec<Cell> {
        matching(&some(), typed, &Order::default())
    }

    /// Those cells as the rows of the list of every cell.
    fn rows(typed: &str) -> Vec<Found> {
        answering(typed).into_iter().map(Found::Cell).collect()
    }

    fn addresses(found: &[Cell]) -> Vec<&str> {
        found.iter().map(|cell| cell.address.as_str()).collect()
    }

    #[test]
    fn tab_is_offered_each_cell_by_its_address_in_the_list_s_order() {
        let offered = offered(&some(), &Order::default());
        let said: Vec<(&str, &str)> = offered
            .iter()
            .map(|(address, name)| (address.as_str(), name.as_str()))
            .collect();
        assert_eq!(
            said,
            [
                ("ROOMS2", "Keys for Rooms"),
                ("MIRROR", "The Mirror Builds"),
                ("GATE01", "Gate on a Room"),
                ("ROOMS1", "Rooms Link to Rooms"),
                ("OLDONE", "An Old Room"),
            ],
            "what needs him first, and the dormant one last, each with its name"
        );
    }

    /// What a window with no cell asked for opens on, where `joins`
    /// says which cells can be joined.
    fn opening_on(all: &[Cell], joins: impl Fn(&str) -> bool) -> Result<Opening<()>, Failure> {
        opening_after(all, None, joins)
    }

    /// That, where the cell he was in last was kept as `last`.
    fn opening_after(
        all: &[Cell],
        last: Option<&str>,
        joins: impl Fn(&str) -> bool,
    ) -> Result<Opening<()>, Failure> {
        opening(all, &Order::default(), last, |cell| {
            Ok(if joins(&cell.address) {
                Ok(())
            } else {
                let what = format!("{} has nothing to join", cell.address);
                Err(Failure::new(Exit::NotFound, what).because("it ended"))
            })
        })
    }

    /// That, as its address and whether the finder floats.
    fn opens(all: &[Cell], joins: impl Fn(&str) -> bool) -> Result<(String, bool), String> {
        opening_on(all, joins)
            .map(|opening| (opening.cell.address, opening.chooses))
            .map_err(|why| why.json(false).to_string())
    }

    #[test]
    fn no_cell_asked_for_opens_the_first_that_needs_him_and_floats_no_finder() {
        // By name, Keys for Rooms comes before The Mirror Builds.
        assert_eq!(opens(&some(), |_| true), Ok(("ROOMS2".to_owned(), false)));
    }

    #[test]
    fn a_cell_that_can_t_be_joined_is_passed_over_for_the_next_listed() {
        let opened = opens(&some(), |address| address != "ROOMS2");
        assert_eq!(opened, Ok(("MIRROR".to_owned(), false)));
        // Past the last that needs him, the next listed is one he
        // chooses from.
        let opened = opens(&some(), |address| !matches!(address, "ROOMS2" | "MIRROR"));
        assert_eq!(opened, Ok(("GATE01".to_owned(), true)));
        // The cells passed over are said, so the window names no key
        // to them; none is where the first listed joined.
        let shut = |joins: fn(&str) -> bool| {
            opening_on(&some(), joins)
                .map(|opening| opening.shut)
                .map_err(|why| why.what)
        };
        assert_eq!(
            shut(|address| !matches!(address, "ROOMS2" | "MIRROR")),
            Ok(vec!["ROOMS2".to_owned(), "MIRROR".to_owned()])
        );
        assert_eq!(shut(|_| true), Ok(vec![]));
    }

    #[test]
    fn where_none_needs_him_the_cell_he_was_in_last_opens_with_no_finder_over_it() {
        let quiet: Vec<Cell> = some()
            .into_iter()
            .filter(|cell| cell.standing != Standing::NeedsYou)
            .collect();
        let after = |all: &[Cell], last: &str, joins: fn(&str) -> bool| {
            opening_after(all, Some(last), joins)
                .map(|opening| (opening.cell.address, opening.chooses, opening.shut))
                .map_err(|why| why.what)
        };
        // The rooms are listed after the gate, and are where he was.
        assert_eq!(
            after(&quiet, "ROOMS1", |_| true),
            Ok(("ROOMS1".to_owned(), false, vec![]))
        );
        // A cell that needs him goes before where he was, as ever.
        assert_eq!(
            after(&some(), "ROOMS1", |_| true),
            Ok(("ROOMS2".to_owned(), false, vec![]))
        );
        // One the node no longer holds is no cell to open: the portal
        // guesses as it did, and floats the finder over its guess.
        assert_eq!(
            after(&quiet, "LONGGONE", |_| true),
            Ok(("GATE01".to_owned(), true, vec![]))
        );
        // So does one that can't be joined, which is passed over once.
        assert_eq!(
            after(&quiet, "ROOMS1", |address| address != "ROOMS1"),
            Ok(("GATE01".to_owned(), true, vec!["ROOMS1".to_owned()]))
        );
        // Where none that needs him can be joined, where he was goes
        // before the rest, the cells passed over said.
        assert_eq!(
            after(&some(), "ROOMS1", |address| {
                !matches!(address, "ROOMS2" | "MIRROR")
            }),
            Ok((
                "ROOMS1".to_owned(),
                false,
                vec!["ROOMS2".to_owned(), "MIRROR".to_owned()]
            ))
        );
        // Where he was needs him and can't be joined: it's tried in its
        // turn among those that do and not again after them.
        assert_eq!(
            after(&some(), "MIRROR", |address| {
                !matches!(address, "ROOMS2" | "MIRROR")
            }),
            Ok((
                "GATE01".to_owned(),
                true,
                vec!["ROOMS2".to_owned(), "MIRROR".to_owned()]
            ))
        );
    }

    #[test]
    fn where_no_cell_needs_him_the_first_listed_opens_under_the_finder() {
        let quiet: Vec<Cell> = some()
            .into_iter()
            .filter(|cell| cell.standing != Standing::NeedsYou)
            .collect();
        assert_eq!(opens(&quiet, |_| true), Ok(("GATE01".to_owned(), true)));
    }

    #[test]
    fn no_cell_to_open_says_so_and_none_that_joins_says_why_of_the_first() {
        let none = opens(&[], |_| true).expect_err("nothing was there to open");
        assert!(none.contains("the node holds no cell to open"), "{none}");
        // Why is said of the program by the name it was started by.
        for name in crate::called::NAMES {
            let none = crate::called::started_by(name, || opens(&[], |_| true));
            let none = none.expect_err("nothing was there to open");
            let why = format!("with no cell named, {name} opens the first that needs you");
            assert!(none.contains(&why), "started as {name}: {none}");
        }
        let unjoined = opens(&some(), |_| false).expect_err("nothing joined");
        for part in [
            "none of the node's 5 cells can be joined",
            "the first listed says why: ROOMS2 has nothing to join: it ended",
            "mycelium cells",
        ] {
            assert!(unjoined.contains(part), "{part:?} wasn't said: {unjoined}");
        }
        // One cell alone is said by its own failure, which names it.
        let only = opens(&some()[..1], |_| false).expect_err("nothing joined");
        assert!(
            only.contains("GATE01 has nothing to join") && !only.contains("none of"),
            "{only}"
        );
    }

    #[test]
    fn none_that_joins_ends_with_the_code_the_first_was_refused_with() {
        let out_of_reach = opening(&some(), &Order::default(), None, |_| {
            Ok(Err::<(), _>(Failure::new(
                Exit::Unavailable,
                "out of reach",
            )))
        });
        assert_eq!(
            out_of_reach.map(|_| ()).map_err(|why| why.exit),
            Err(Exit::Unavailable)
        );
        // The cell he was in last is tried before the first listed of
        // those that don't need him, and it's still the first listed
        // whose refusal is said to be that.
        let quiet = [
            cell("GATE01", "Gate on a Room", Standing::Moving),
            cell("ROOMS1", "Rooms Link to Rooms", Standing::Stuck),
        ];
        let none = opening(&quiet, &Order::default(), Some("ROOMS1"), |cell| {
            let what = format!("{} has nothing to join", cell.address);
            Ok(Err::<(), _>(Failure::new(Exit::NotFound, what)))
        });
        assert_eq!(
            none.map(|_| ()).map_err(|why| why.why),
            Err(Some(
                "the first listed says why: GATE01 has nothing to join".to_owned()
            ))
        );
    }

    #[test]
    fn a_node_that_stops_answering_ends_the_search_at_the_cell_it_was_asked_of() {
        let asked = std::cell::Cell::new(0);
        let opened = opening(&some(), &Order::default(), None, |_| {
            asked.set(asked.get() + 1);
            Err::<Result<(), _>, _>(Failure::new(Exit::Unavailable, "the node isn't answering"))
        });
        let said = opened.map(|_| ()).map_err(|why| why.what);
        assert_eq!(said, Err("the node isn't answering".to_owned()));
        assert_eq!(asked.get(), 1, "a silent node was asked of every cell");
    }

    #[test]
    fn a_choice_rests_on_the_cell_of_an_address_and_on_the_first_where_it_isn_t_found() {
        let found = answering("");
        let mut choice = Choice::default();
        choice.rest_on("ROOMS1", &found);
        assert_eq!(
            choice.row(&found).map(|cell| cell.address.as_str()),
            Some("ROOMS1")
        );
        assert_eq!(choice.at(), 3);
        choice.rest_on("NOSUCH", &found);
        assert_eq!(
            choice.at(),
            0,
            "a cell not listed left the choice off the first"
        );
    }

    fn theme() -> Theme {
        Theme::of(
            &[],
            &[
                ("separator", "\u{b7}"),
                ("cursor", ">"),
                ("waitsOnJoel", "W"),
                ("caution", "!"),
                ("running", "~"),
                ("stopped", "#"),
            ],
        )
    }

    /// The frame's rows as a finder over an empty cell draws them.
    fn drawn(columns: u16, rows: u16, shows: &Shows) -> (Vec<String>, Option<Caret>) {
        let mut frame = Frame::new(columns, rows + 1);
        let caret = draw(&mut frame, rows, shows, &theme());
        ((0..=rows).map(|row| frame.row_text(row)).collect(), caret)
    }

    #[test]
    fn the_cells_a_word_wasn_t_looked_for_in_are_said_at_the_end_of_the_prompt_s_row() {
        let said = |columns: u16, typed: &str, cells: usize| {
            let shows = Shows {
                lists: Lists::Search,
                typed,
                ..resting(&[], None)
            };
            let mut frame = Frame::new(columns, 25);
            draw(&mut frame, 24, &shows, &theme());
            unsearched(&mut frame, 24, &shows, cells, &theme());
            frame.row_text(4).trim().to_owned()
        };
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        assert_eq!(said(80, "keys", 0), "> keys", "every cell was searched");
        let many = "12 cells on other machines not searched";
        assert_eq!(said(80, "keys", 12), across("> keys", many));
        let one = "1 cell on another machine not searched";
        assert_eq!(said(80, "keys", 1), across("> keys", one));
        let more = "1,200 cells on other machines not searched";
        assert_eq!(said(80, "keys", 1200), across("> keys", more));
        // A narrow row says it in fewer words, and one what's typed
        // fills says none of it: what he types is never cut for it.
        let narrow = said(40, "keys", 12);
        assert!(narrow.ends_with("  12 not searched"), "in brief: {narrow}");
        assert!(!narrow.contains("machines"), "no room for it: {narrow}");
        let wordy = "k".repeat(44);
        assert_eq!(said(80, &wordy, 12), format!("> {wordy}"), "typed alone");
    }

    /// What a finder over `found` shows at rest on its second cell.
    fn resting<'a>(found: &'a [Found], seen: Option<&'a Value>) -> Shows<'a> {
        Shows {
            lists: Lists::Cells,
            quest: None,
            asks: &[],
            numbered: &[],
            typed: "",
            found,
            all: 5,
            chosen: 1,
            seen,
            waited: &[],
            unread: false,
            lit: None,
            moving: false,
            side: 0,
        }
    }

    /// A session that says each of its three lines.
    fn said() -> Value {
        json!({"presence": {"strip": {
            "landed": {"text": "The hourly build is green"},
            "now": {"text": "Nothing: it waits"},
            "waitingOn": {"text": "Joel, to say which rooms"},
        }}})
    }

    /// Whether a finder in a window of this size shows its preview.
    fn previews(columns: u16, rows: u16) -> bool {
        let found = self::rows("");
        let shows = resting(&found, None);
        let (rows, _) = drawn(columns, rows, &shows);
        rows.iter()
            .any(|row| row.trim_end().ends_with("MIRROR") && row.contains("needs you"))
    }

    #[test]
    fn a_preview_is_shown_from_the_least_window_that_holds_it_whole_and_in_none_smaller() {
        // A hundred squares of words is 130 of window; six rows of
        // preview beside a list is ten of cell, and under one, nineteen.
        assert!(previews(130, 10), "the least window with one beside");
        assert!(!previews(130, 9), "a wide window too short for one kept it");
        assert!(previews(129, 19), "the least window with one under");
        assert!(
            !previews(129, 18),
            "a narrow window too short for one kept it"
        );
    }

    #[test]
    fn a_wide_window_too_short_for_the_preview_keeps_its_lines_off_the_cell() {
        let found = rows("");
        let seen = said();
        let shows = resting(&found, Some(&seen));
        for cell_rows in [8, 9] {
            let (rows, _) = drawn(140, cell_rows, &shows);
            assert!(
                !rows.iter().any(|row| row.contains("Joel, to say")),
                "a line of the preview was drawn in {cell_rows} rows: {rows:#?}"
            );
            assert_eq!(
                rows[usize::from(cell_rows) - 1],
                "",
                "the cell's row was drawn on"
            );
        }
        let (rows, _) = drawn(140, 10, &shows);
        assert!(
            rows[7].ends_with("waits on  Joel, to say which rooms"),
            "{rows:#?}"
        );
        assert_eq!(
            rows[8..],
            ["", "", ""],
            "the third line took the step, or the cell's row"
        );
    }

    #[test]
    fn the_float_covers_what_the_cell_shows_under_it_and_nothing_beside_it() {
        let found = rows("");
        let shows = resting(&found, None);
        let mut frame = Frame::new(80, 25);
        for row in 0..24 {
            frame.write(0, row, &"x".repeat(80), Style::default(), 80);
        }
        draw(&mut frame, 24, &shows, &theme());
        // Sixty-four across from 8 and nineteen down from 2.
        for row in 0..24 {
            let text = frame.row_text(row);
            let under: String = text.chars().skip(8).take(64).collect();
            if (2..21).contains(&row) {
                assert!(
                    !under.contains('x'),
                    "the cell shows through row {row}: {text:?}"
                );
                assert!(
                    text.starts_with("xxxxxxxx") && text.ends_with("xxxxxxxx"),
                    "the float took the cell's squares beside it on row {row}: {text:?}"
                );
            } else {
                assert_eq!(text, "x".repeat(80), "the float drew on row {row}");
            }
        }
    }

    #[test]
    fn the_chosen_row_alone_is_drawn_as_chosen_in_the_selection_s_colour() {
        let found = rows("");
        let shows = resting(&found, None);
        let selection = Color::AnsiValue(8);
        let themed = Theme::of(&[("selection", selection)], &[("waitsOnJoel", "W")]);
        let mut frame = Frame::new(80, 25);
        draw(&mut frame, 24, &shows, &themed);
        // The list starts on row 6, at the tenth square.
        let grounds: Vec<bool> = (6..11)
            .map(|row| frame.get(12, row).style.ground == selection)
            .collect();
        assert_eq!(grounds, [false, true, false, false, false]);
        assert!(
            frame.row_text(7).contains("The Mirror Builds"),
            "the wrong row"
        );
        // With no theme, the chosen row is turned about instead.
        let mut frame = Frame::new(80, 25);
        draw(&mut frame, 24, &shows, &theme());
        let turned: Vec<bool> = (6..11)
            .map(|row| frame.get(12, row).style.looks.has(Looks::INVERSE))
            .collect();
        assert_eq!(turned, [false, true, false, false, false]);
    }

    #[test]
    fn rows_selected_are_drawn_as_the_chosen_one_and_rows_copied_turned_about() {
        let found = rows("");
        let selection = Color::AnsiValue(8);
        let themed = Theme::of(&[("selection", selection)], &[("waitsOnJoel", "W")]);
        let lit = |first: usize, last: usize, copied: bool, theme: &Theme| {
            let lit = Some(LitRows {
                first,
                last,
                copied,
            });
            let shows = Shows {
                lit,
                ..resting(&found, None)
            };
            let mut frame = Frame::new(80, 25);
            draw(&mut frame, 24, &shows, theme);
            frame
        };
        // The list starts on row 6, at the tenth square, and the
        // choice is on its second row.
        let on = |frame: &Frame, has: &dyn Fn(Style) -> bool| -> Vec<bool> {
            (6..11).map(|row| has(frame.get(12, row).style)).collect()
        };
        let grounded = |style: Style| style.ground == selection;
        let turned = |style: Style| style.looks.has(Looks::INVERSE);
        let dimmed = |style: Style| style.looks.has(Looks::DIM);
        // Rows selected are on the chosen row's ground, each of them.
        let frame = lit(1, 3, false, &themed);
        assert_eq!(on(&frame, &grounded), [false, true, true, true, false]);
        assert_eq!(on(&frame, &turned), [false; 5], "selected, they flash");
        // Rows just copied are that turned about, the chosen one too.
        let frame = lit(0, 1, true, &themed);
        assert_eq!(on(&frame, &grounded), [true, true, false, false, false]);
        assert_eq!(on(&frame, &turned), [true, true, false, false, false]);
        // With no theme the chosen row is turned about already, so
        // rows selected are, and rows copied are dimmed besides.
        let frame = lit(1, 2, false, &theme());
        assert_eq!(on(&frame, &turned), [false, true, true, false, false]);
        assert_eq!(on(&frame, &dimmed), [false; 5], "selected, they flash");
        let frame = lit(2, 3, true, &theme());
        assert_eq!(on(&frame, &turned), [false, true, true, true, false]);
        assert_eq!(on(&frame, &dimmed), [false, false, true, true, false]);
    }

    #[test]
    fn a_row_reads_for_his_clipboard_as_what_it_s_called_and_what_its_end_says() {
        let cells = some();
        // A cell is its name and its address, two spaces between.
        let gate = Found::Cell(cells[0].clone());
        assert_eq!(reads(&gate), "Gate on a Room  GATE01");
        // A list is its title and how many it holds, and a quest its
        // name and how many cells work on it.
        assert_eq!(reads(&Found::List(Lists::Cells, 1012)), "Cells  1,012");
        let quest = Quest {
            id: "QEST-A".to_owned(),
            name: "Rooms for Everyone".to_owned(),
            cells: cells.clone(),
        };
        assert_eq!(reads(&Found::Quest(quest)), "Rooms for Everyone  5");
        // A line a cell says is set in as its row is, with no end to
        // say, and nothing trails it.
        let now = line(&cells[0], "now", "  now      Reading the room's log");
        assert_eq!(reads(&now), "  now      Reading the room's log");
        // A name from outside that holds a line's end is one line.
        let broken = Found::Cell(cell("TWO001", "Two\nLines", Standing::Moving));
        assert_eq!(reads(&broken), "Two Lines  TWO001");
    }

    #[test]
    fn what_needs_joel_is_first_and_the_dormant_last_and_by_name_where_none_said_a_turn() {
        assert_eq!(
            addresses(&answering("")),
            ["ROOMS2", "MIRROR", "GATE01", "ROOMS1", "OLDONE"]
        );
    }

    /// Noon on 8 December 2026, in seconds since 1970.
    const NOON: i64 = 20_795 * 86_400 + 12 * 3600;

    fn at(address: &str, instant: &str) -> (String, String) {
        (
            address.to_owned(),
            format!("2026-12-08T{instant}.000000000"),
        )
    }

    #[test]
    fn cells_that_need_him_are_listed_longest_wait_first_and_one_that_says_no_time_after() {
        let mut all = some();
        all.push(cell("LANES1", "Lanes Are Woven", Standing::NeedsYou));
        all.push(cell(
            "ASKING",
            "A Cell That Says No Time",
            Standing::NeedsYou,
        ));
        all.push(cell("BEGUN1", "Begun With the Mirror", Standing::NeedsYou));
        let order = Order {
            // The turns say another order at every step, and place
            // only the two whose sessions say no time.
            turns: Turns::from([
                at("ROOMS2", "11:30:00"),
                at("MIRROR", "11:00:00"),
                at("LANES1", "10:00:00"),
                at("ASKING", "09:00:00"),
            ]),
            waits: Waits::from([
                at("MIRROR", "09:30:00"),
                at("BEGUN1", "09:30:00"),
                at("ROOMS2", "10:00:00"),
                // A wait still held for a cell that needs him no more
                // places nothing: that cell is after the gate still,
                // by its name.
                at("ROOMS1", "01:00:00"),
            ]),
        };
        let listed = matching(&all, "", &order);
        assert_eq!(
            addresses(&listed),
            [
                "BEGUN1", "MIRROR", "ROOMS2", "LANES1", "ASKING", "GATE01", "ROOMS1", "OLDONE"
            ],
            "two that began together go by name, and one with no time by its turn"
        );
        // The first row is Tab's first offer and the cell a bare
        // portal opens on, with no finder over it.
        assert_eq!(offered(&all, &order)[0].0, "BEGUN1");
        let opened = opening(&all, &order, None, |_| Ok(Ok(()))).expect("each joins");
        assert_eq!(
            (opened.cell.address.as_str(), opened.chooses),
            ("BEGUN1", false)
        );
        // Next goes round them in the same order, but that the two
        // with no time go by name, which no turn taken moves.
        let mut ring: Vec<Cell> = listed[..5].to_vec();
        ring.sort_by(|one, other| round(one, &order.waits).cmp(&round(other, &order.waits)));
        assert_eq!(
            addresses(&ring),
            ["BEGUN1", "MIRROR", "ROOMS2", "ASKING", "LANES1"]
        );
    }

    #[test]
    fn what_needs_him_is_first_then_the_newest_turn_however_each_stands_and_the_dormant_last() {
        let mut all = some();
        all.push(cell("LAUNCH", "A Launcher Finds a Cell", Standing::Quiet));
        let order = Order {
            // The stuck one took an older turn than the quiet one,
            // and the dormant one a newer than either, which is
            // last still.
            turns: Turns::from([
                at("MIRROR", "11:30:00"),
                at("OLDONE", "11:00:00"),
                at("LAUNCH", "10:30:00"),
                at("ROOMS1", "10:00:00"),
                at("GATE01", "08:00:00"),
            ]),
            waits: Waits::from([at("MIRROR", "09:30:00"), at("ROOMS2", "09:00:00")]),
        };
        assert_eq!(
            addresses(&matching(&all, "", &order)),
            ["ROOMS2", "MIRROR", "LAUNCH", "ROOMS1", "GATE01", "OLDONE"],
            "the two that need him, longest wait first, then by the turns taken"
        );
        // What's typed takes cells out and moves none.
        assert_eq!(
            addresses(&matching(&all, "room", &order)),
            ["ROOMS2", "ROOMS1", "GATE01", "OLDONE"]
        );
        // The gate takes a turn, and is first of those that don't
        // need him: a turn moves none that does.
        let mut later = order;
        later.turns.extend([at("GATE01", "11:45:00")]);
        assert_eq!(
            addresses(&matching(&all, "", &later)),
            ["ROOMS2", "MIRROR", "GATE01", "LAUNCH", "ROOMS1", "OLDONE"]
        );
    }

    #[test]
    fn a_row_says_how_long_its_cell_has_waited_or_that_it_isn_t_read_yet() {
        let found = answering("");
        let order = Order {
            turns: Turns::new(),
            waits: Waits::from([at("MIRROR", "09:30:00"), at("GATE01", "08:00:00")]),
        };
        let said = |unread: bool| -> Vec<(String, String)> { waited(&found, &order, unread, NOON) };
        let pair = |address: &str, said: &str| (address.to_owned(), said.to_owned());
        // Once read, a cell whose session says no time says nothing,
        // and a cell that doesn't need him never says a wait.
        assert_eq!(said(false), [pair("MIRROR", "2 h")]);
        assert_eq!(
            said(true),
            [pair("ROOMS2", "not read yet"), pair("MIRROR", "2 h")]
        );
        let unread = said(true);
        let listed = rows("");
        let shows = Shows {
            waited: &unread,
            ..resting(&listed, None)
        };
        let row = |rows: &[String], name: &str| {
            let row = rows.iter().find(|row| row.contains(name));
            row.map(|row| row.trim().to_owned()).unwrap_or_default()
        };
        // Eighty columns float a list sixty across: the wait stands
        // two squares before the address, at the row's end.
        let (rows, _) = drawn(80, 14, &shows);
        assert_eq!(
            row(&rows, "The Mirror"),
            format!("W The Mirror Builds{}2 h  MIRROR", " ".repeat(30))
        );
        assert_eq!(
            row(&rows, "Keys for"),
            format!("W Keys for Rooms{}not read yet  ROOMS2", " ".repeat(24))
        );
        // A row too narrow for both gives up its address for the wait,
        // and its wait where the name would be cut under twelve, where
        // the address may fit again.
        let (rows, _) = drawn(34, 11, &shows);
        assert_eq!(row(&rows, "The Mirror"), "W The Mirror Builds    2 h");
        assert_eq!(row(&rows, "Keys for"), "W Keys for Rooms    ROOMS2");
    }

    #[test]
    fn a_row_of_a_cell_that_doesn_t_need_him_says_how_long_ago_it_took_a_turn() {
        let found = answering("");
        let order = Order {
            // The mirror took a turn a minute ago and has waited on him
            // since hours before: its row says the wait, which is what
            // places it. The keys' cell needs him and says no time.
            turns: Turns::from([
                at("MIRROR", "11:59:00"),
                at("ROOMS2", "11:00:00"),
                at("GATE01", "11:45:00"),
                at("ROOMS1", "08:10:00"),
            ]),
            waits: Waits::from([at("MIRROR", "09:30:00")]),
        };
        let pair = |address: &str, said: &str| (address.to_owned(), said.to_owned());
        let said = waited(&found, &order, false, NOON);
        // The old room has said no turn, and says nothing.
        assert_eq!(
            said,
            [
                pair("MIRROR", "2 h"),
                pair("GATE01", "15 min"),
                pair("ROOMS1", "3 h")
            ]
        );
        let listed = rows("");
        let shows = Shows {
            waited: &said,
            ..resting(&listed, None)
        };
        let (rows, _) = drawn(80, 14, &shows);
        let row = |name: &str| {
            let row = rows.iter().find(|row| row.contains(name));
            row.map(|row| row.trim().to_owned()).unwrap_or_default()
        };
        // How long ago stands where a wait does: two squares before
        // the address, at the row's end.
        assert!(
            row("Gate on a Room").ends_with("   15 min  GATE01"),
            "the gate's row doesn't say its turn: {:?}",
            row("Gate on a Room")
        );
        assert!(
            row("Rooms Link").ends_with("   3 h  ROOMS1"),
            "the rooms' row doesn't say its turn: {:?}",
            row("Rooms Link")
        );
        let old = row("An Old Room");
        let words: Vec<&str> = old.split_whitespace().skip(1).collect();
        assert_eq!(
            words,
            ["An", "Old", "Room", "OLDONE"],
            "a cell that said no turn says one"
        );
    }

    #[test]
    fn cells_are_listed_newest_turn_first_however_they_stand_and_one_that_said_none_last() {
        let mut all = some();
        all.push(cell("LAUNCH", "A Launcher Finds a Cell", Standing::Moving));
        all.push(cell("MAPSIT", "The Map Draws", Standing::Moving));
        let turned = |address: &str, at: &str| (address.to_owned(), at.to_owned());
        let turns = Turns::from([
            turned("MIRROR", "2026-12-07T03:53:45.575Z"),
            turned("ROOMS2", "2026-12-07T03:53:45.574Z"),
            turned("MAPSIT", "2026-12-07T04:10:00.000Z"),
            turned("GATE01", "2026-12-06T23:59:59.999Z"),
            // A stuck cell is among the moving by the turn it took.
            turned("ROOMS1", "2026-12-07T04:00:00.000Z"),
            // A dormant one is last whatever turn it took.
            turned("OLDONE", "2026-12-07T04:30:00.000Z"),
        ]);
        let turns = Order {
            turns,
            waits: Waits::new(),
        };
        assert_eq!(
            addresses(&matching(&all, "", &turns)),
            [
                "MIRROR", "ROOMS2", "MAPSIT", "ROOMS1", "GATE01", "LAUNCH", "OLDONE"
            ]
        );
        // Where none needs him, the window opens on the first of them.
        let moving = matching(&all, "a", &turns);
        assert_eq!(addresses(&moving), ["MAPSIT", "GATE01", "LAUNCH", "OLDONE"]);
        let opened = opening(&moving, &turns, None, |_| Ok(Ok(())))
            .map(|opening| (opening.cell.address, opening.chooses))
            .map_err(|why| why.what);
        assert_eq!(opened, Ok(("MAPSIT".to_owned(), true)));
    }

    #[test]
    fn a_cell_answers_when_its_name_or_address_holds_every_word_typed() {
        assert_eq!(
            addresses(&answering("room")),
            ["ROOMS2", "GATE01", "ROOMS1", "OLDONE"]
        );
        assert_eq!(addresses(&answering("ROOMS link")), ["ROOMS1"]);
        assert_eq!(addresses(&answering("mirror  ")), ["MIRROR"]);
        assert_eq!(addresses(&answering("rooms2")), ["ROOMS2"]);
        assert_eq!(addresses(&answering("nothing so named")), [""; 0]);
    }

    #[test]
    fn the_choice_stops_at_the_list_s_ends_and_follows_its_cell_as_the_list_moves() {
        let found = answering("");
        let mut choice = Choice::default();
        choice.first(&found);
        choice.by(-1, &found);
        assert_eq!(
            choice.row(&found).map(|cell| cell.address.as_str()),
            Some("ROOMS2")
        );
        choice.by(3, &found);
        assert_eq!(
            choice.row(&found).map(|cell| cell.address.as_str()),
            Some("ROOMS1")
        );
        // The cell above it stops needing Joel, and so is listed after.
        let mut moved = some();
        moved[1].standing = Standing::Quiet;
        let found = matching(&moved, "", &Order::default());
        choice.settle(&found);
        assert_eq!(
            (
                choice.at(),
                choice.row(&found).map(|cell| cell.address.as_str())
            ),
            (2, Some("ROOMS1")),
            "the choice stayed on its row and not on its cell"
        );
        // Its own cell goes, and the choice stays on the row it had.
        let found = matching(&moved[..2], "", &Order::default());
        choice.settle(&found);
        assert_eq!(choice.at(), 1);
        choice.by(40, &found);
        assert_eq!(choice.at(), 1, "the choice passed the list's end");
        // Round an end it goes on from the other, and says it did.
        assert!(choice.round(1, &found), "round the bottom went unsaid");
        assert_eq!(choice.at(), 0);
        assert!(!choice.round(1, &found), "a row on was said to go round");
        assert!(choice.round(-2, &found), "round the top went unsaid");
        assert_eq!(choice.at(), 1);
        let none: [Cell; 0] = [];
        assert!(!choice.round(1, &none), "a list of none was gone round");
        choice.settle(&none);
        assert_eq!(choice.row(&none), None);
    }

    #[test]
    fn a_wide_window_holds_the_preview_beside_the_list_with_the_cell_on_every_side() {
        let found = rows("");
        let seen = json!({"presence": {"strip": {
            "landed": {"text": "The keys check is merged"},
            "now": {"text": "Cutting the rooms' keys"},
            "waitingOn": {"text": "Joel, to say which rooms"},
        }}});
        let shows = Shows {
            lists: Lists::Cells,
            quest: None,
            asks: &[],
            numbered: &[],
            typed: "ro",
            found: &found,
            all: 1012,
            chosen: 0,
            seen: Some(&seen),
            waited: &[],
            unread: false,
            lit: None,
            moving: false,
            side: 0,
        };
        let (rows, caret) = drawn(140, 30, &shows);
        // Four fifths of 140 is 112 across, from 14, and of 30 is 24
        // down, from 3; its words start two squares in.
        assert_eq!(
            rows[..3],
            ["", "", ""],
            "the cell doesn't show over the float"
        );
        assert_eq!(rows[27..], ["", "", "", ""], "nor under it, over the line");
        // The list is 52 squares from 16, and the preview 52 from 72.
        let beside = |row: &str| -> (String, String) {
            let squares: Vec<char> = row.chars().collect();
            let part = |from: usize, to: usize| -> String {
                let part: String = squares.iter().take(to).skip(from).collect();
                part.trim_end().to_owned()
            };
            assert_eq!(part(0, 16), "", "the float's words start early: {row:?}");
            assert_eq!(part(68, 72), "", "no shade parts the two: {row:?}");
            (part(16, 68), part(72, 140))
        };
        let both = |list: &str, preview: &str| (list.to_owned(), preview.to_owned());
        let count = format!("Cells{}5 of 1,012", " ".repeat(37));
        assert_eq!(beside(&rows[4]), both(&count, "Keys for Rooms"));
        assert_eq!(beside(&rows[5]), both("> ro", "W needs you \u{b7} ROOMS2"));
        assert_eq!(caret.map(|caret| (caret.column, caret.row)), Some((20, 5)));
        assert_eq!(beside(&rows[6]), both(&"\u{2500}".repeat(52), ""));
        let listed = |mark: &str, name: &str, address: &str| {
            let gap = 52 - mark.len() - 1 - name.len() - address.len();
            format!("{mark} {name}{}{address}", " ".repeat(gap))
        };
        assert_eq!(
            beside(&rows[7]),
            both(
                &listed("W", "Keys for Rooms", "ROOMS2"),
                "landed    The keys check is merged"
            )
        );
        assert_eq!(
            beside(&rows[8]),
            both(
                &listed("W", "The Mirror Builds", "MIRROR"),
                "now       Cutting the rooms' keys"
            )
        );
        assert_eq!(
            beside(&rows[9]),
            both(
                &listed("~", "Gate on a Room", "GATE01"),
                "waits on  Joel, to say which rooms"
            )
        );
        assert_eq!(
            beside(&rows[10]),
            both(&listed("!", "Rooms Link to Rooms", "ROOMS1"), "")
        );
        assert_eq!(
            beside(&rows[11]),
            both(&listed("#", "An Old Room", "OLDONE"), "")
        );
        // A session the node hasn't said yet says so where its lines
        // go, and one it has said that keeps no lines says nothing
        // there: the two aren't shown alike.
        let unread = Shows {
            seen: None,
            ..shows
        };
        let (rows, _) = drawn(140, 30, &unread);
        let first = listed("W", "Keys for Rooms", "ROOMS2");
        assert_eq!(beside(&rows[7]), both(&first, "its lines aren't read yet"));
        let keeps_none = json!({"held": "h1"});
        let read = Shows {
            seen: Some(&keeps_none),
            ..unread
        };
        let (rows, _) = drawn(140, 30, &read);
        assert_eq!(beside(&rows[7]), both(&first, ""));
        assert!(
            !rows.iter().any(|row| row.contains("read yet")),
            "a session that was read and keeps no lines is said unread"
        );
    }

    #[test]
    fn a_narrow_window_holds_the_preview_under_the_list_and_a_short_one_gives_it_up() {
        let found = rows("");
        let seen = said();
        let shows = resting(&found, Some(&seen));
        let (rows, _) = drawn(80, 24, &shows);
        // Sixty-four across from 8, nineteen down from 2: three rows of
        // head, fourteen rows less seven of list, then the preview.
        // The last of its rows is the step's, under a third line.
        assert!(
            rows[6].trim_start().starts_with("W Keys for Rooms"),
            "{:?}",
            rows[6]
        );
        assert!(
            rows[7].trim_start().starts_with("W The Mirror Builds"),
            "{:?}",
            rows[7]
        );
        assert_eq!(
            rows[13], "",
            "no row of shade parts the list from the preview"
        );
        assert_eq!(rows[14].trim(), "The Mirror Builds", "{:?}", rows[14]);
        assert_eq!(rows[15].trim(), "W needs you \u{b7} MIRROR");
        assert_eq!(rows[19].trim(), "waits on  Joel, to say which rooms");
        assert_eq!(
            rows[20..],
            ["", "", "", "", ""],
            "the preview's last line took the step under it, or the cell's row"
        );
        let (rows, _) = drawn(80, 12, &shows);
        assert!(
            !rows.iter().any(|row| row.trim() == "The Mirror Builds"),
            "a short window kept its preview: {rows:#?}"
        );
        assert_eq!(rows[0], "", "the cell doesn't show over a short float");
        assert_eq!(rows[10..], ["", "", ""], "nor between it and the line");
    }

    #[test]
    fn a_window_with_no_room_for_one_row_of_list_floats_nothing() {
        assert!(fits(34, 8), "the least window that floats one");
        assert!(!fits(33, 8) && !fits(34, 7), "a smaller one floated one");
        let shows = Shows {
            lists: Lists::Cells,
            quest: None,
            asks: &[],
            numbered: &[],
            typed: "",
            found: &[],
            all: 0,
            chosen: 0,
            seen: None,
            waited: &[],
            unread: false,
            lit: None,
            moving: false,
            side: 0,
        };
        let (rows, caret) = drawn(33, 8, &shows);
        assert_eq!((rows.concat().as_str(), caret), ("", None));
    }

    #[test]
    fn a_list_longer_than_its_rows_shows_the_page_the_choice_is_on() {
        let many: Vec<Found> = (0..40)
            .map(|at| {
                Found::Cell(cell(
                    &format!("CELL{at:02}"),
                    &format!("Cell {at:02}"),
                    Standing::Quiet,
                ))
            })
            .collect();
        let shows = Shows {
            lists: Lists::Cells,
            quest: None,
            asks: &[],
            numbered: &[],
            typed: "",
            found: &many,
            all: 40,
            chosen: 17,
            seen: None,
            waited: &[],
            unread: false,
            lit: None,
            moving: false,
            side: 0,
        };
        // Thirty-four columns by eleven rows of cell hold three of list.
        let (rows, _) = drawn(34, 11, &shows);
        let listed: Vec<&str> = rows[5..9].iter().map(|row| row.trim()).collect();
        let row = |at: u8| format!("Cell {at}             CELL{at}");
        assert_eq!(listed, [row(15), row(16), row(17), String::new()]);
        // Once the keys move the choice the caret is a block before
        // the chosen row's words, and no bar in the prompt.
        let moving = Shows {
            moving: true,
            ..shows
        };
        let (rows, caret) = drawn(34, 11, &moving);
        let before = rows[7].find("Cell 17").and_then(|at| at.checked_sub(1));
        assert_eq!(
            caret.map(|caret| (Some(usize::from(caret.column)), caret.row, caret.shape)),
            Some((before, 7, Shape::Block))
        );
        let page = page(34, 11, Lists::Cells);
        assert_eq!(page, 3, "a page isn't the rows of list shown");
    }

    #[test]
    fn nothing_found_is_said_and_what_s_typed_past_the_prompt_shows_its_end() {
        let typed = "a very long line of words typed into a narrow prompt";
        let shows = Shows {
            lists: Lists::Cells,
            quest: None,
            asks: &[],
            numbered: &[],
            typed,
            found: &[],
            all: 5,
            chosen: 0,
            seen: None,
            waited: &[],
            unread: false,
            lit: None,
            moving: false,
            side: 0,
        };
        let (rows, caret) = drawn(34, 9, &shows);
        assert_eq!(rows[3].trim(), "> ed into a narrow prompt");
        assert_eq!(rows[5].trim(), "no cell answers that");
        assert_eq!(caret.map(|caret| caret.row), Some(3));
    }

    /// A row of what a cell says, as the search across them lists it.
    fn line(cell: &Cell, field: &str, says: &str) -> Found {
        Found::Line(Line {
            key: format!("{} {field}", cell.address),
            cell: cell.clone(),
            says: says.to_owned(),
            start: 12,
            older: false,
        })
    }

    #[test]
    fn a_choice_on_a_line_its_cell_says_no_more_falls_to_that_cell_s_row() {
        let cells = some();
        let found = [
            Found::Cell(cells[0].clone()),
            line(&cells[0], "landed", "  landed    Green"),
            line(&cells[0], "now", "  now       Reading"),
            Found::Cell(cells[1].clone()),
            line(&cells[1], "now", "  now       Mirroring"),
        ];
        let mut choice = Choice::default();
        choice.rest_on("GATE01 now", &found);
        assert_eq!(choice.at(), 2, "the gate's second line");
        // The line goes and its cell stays: the row at its place is
        // another cell's, which the choice doesn't fall to.
        let left = [&found[..2], &found[3..]].concat();
        choice.settle(&left);
        assert_eq!(choice.at(), 0, "off the cell whose line it was");
        assert_eq!(choice.keyed(&left).as_deref(), Some("GATE01"));
        // With its cell gone too, it stays on the row it stood at.
        choice.rest_on("GATE01 now", &found);
        choice.settle(&found[3..]);
        assert_eq!(choice.at(), 1, "not the row it stood at");
    }

    #[test]
    fn a_line_heading_a_page_names_its_cell_and_a_long_one_stays_set_in_under_it() {
        let cells = some();
        let long = "  waits on  Joel, to say which of the rooms it runs in and when it may";
        // Cut where the list ends, its last word would end a square
        // past it were the inset not counted.
        let asks = "  asks      Which of the seven rooms should the mirror build first or last";
        let found = [
            Found::Cell(cells[0].clone()),
            line(&cells[0], "landed", "  landed    Green"),
            line(&cells[0], "now", "  now       Reading"),
            line(&cells[0], "waitingOn", "  waits on  A build"),
            Found::Cell(cells[1].clone()),
            line(&cells[1], "landed", "  landed    Mirrored"),
            line(&cells[1], "now", "  now       Mirroring"),
            line(&cells[1], "waitingOn", long),
            line(&cells[1], "asks", asks),
        ];
        let shows = Shows {
            lists: Lists::Search,
            all: 9,
            chosen: 8,
            ..resting(&found, None)
        };
        // A page is seven rows, so the second starts on the mirror's
        // third line, its cell's row on the page before.
        let (rows, _) = drawn(80, 24, &shows);
        let listed: Vec<&str> = rows[6..8].iter().map(|row| row.trim_end()).collect();
        let inset = listed[1].len() - listed[1].trim_start().len();
        let row = |at: usize| &listed[at][inset - 2..];
        assert!(
            row(0).starts_with("  waits on  Joel, to say which") && row(0).ends_with("  MIRROR"),
            "a long line heading a page, set in and named: {:?}",
            row(0)
        );
        assert_eq!(row(0).chars().count(), 60, "it ends past the list");
        assert!(
            !row(0).contains("when it may"),
            "it wasn't cut: {:?}",
            row(0)
        );
        assert_eq!(
            row(1),
            "  asks      Which of the seven rooms should the mirror\u{2026}",
            "the next names it too, or runs past the list"
        );
    }

    #[test]
    fn what_the_cells_say_is_listed_under_each_cell_and_a_line_is_previewed_whole_under_it() {
        let cells = some();
        let found = [
            Found::Cell(cells[0].clone()),
            line(&cells[0], "landed", "  landed    The hourly build is green"),
            line(&cells[0], "now", "  now       Nothing: it waits"),
            Found::Cell(cells[1].clone()),
            line(&cells[1], "asks", "  asks      Which rooms first?"),
        ];
        let seen = said();
        let shows = Shows {
            lists: Lists::Search,
            all: 5,
            chosen: 2,
            ..resting(&found, Some(&seen))
        };
        let (rows, _) = drawn(80, 24, &shows);
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        // Each cell's row is as the list of every cell has it, and
        // what it says is under it, set in to where its name starts.
        let listed: Vec<&str> = rows[6..11].iter().map(|row| row.trim_end()).collect();
        let inset = listed[0].len() - listed[0].trim_start().len();
        let row = |at: usize| &listed[at][inset..];
        assert_eq!(rows[3].trim(), across("Search", "5 of 5"));
        assert_eq!(row(0), across("~ Gate on a Room", "GATE01"));
        assert_eq!(row(1), "  landed    The hourly build is green");
        assert_eq!(row(2), "  now       Nothing: it waits");
        assert_eq!(row(3), across("W The Mirror Builds", "MIRROR"));
        assert_eq!(row(4), "  asks      Which rooms first?");
        // A line is previewed under the cell that says it, whole.
        let beside: Vec<&str> = rows[14..18].iter().map(|row| row.trim()).collect();
        let now = "now  Nothing: it waits";
        assert_eq!(
            beside,
            ["Gate on a Room", "~ moving \u{b7} GATE01", "", now]
        );
        let said = "  you said  Link the rooms two at a time, and say which pair you start \
            with before you cut anything, since one of them may still be occupied, and \
            then tell me which you kept and which you let go of, one line for each";
        let long = [line(&cells[0], "said t1", said)];
        // It needs no word of the cell's session: the line is the word.
        let told = Shows {
            lists: Lists::Search,
            all: 1,
            chosen: 0,
            ..resting(&long, None)
        };
        let (rows, _) = drawn(80, 24, &told);
        // Its words run on under their own start, past what it's
        // called, and the last row is cut where three don't hold them.
        let inset = rows[14].len() - rows[14].trim_start().len();
        let beside: Vec<&str> = rows[17..20]
            .iter()
            .map(|row| &row.trim_end()[inset..])
            .collect();
        assert_eq!(
            beside,
            [
                "you said  Link the rooms two at a time, and say which pair",
                "          you start with before you cut anything, since one",
                "          of them may still be occupied, and then tell me\u{2026}",
            ],
            "a long line whole, set in past its name"
        );
        // A name longer than half the preview is cut there, and its
        // words keep the rest.
        let says = "  did weighing in the long way round and back again  The gate's hinges";
        let named = [Found::Line(Line {
            key: "GATE01 did 1".to_owned(),
            cell: cells[0].clone(),
            says: says.to_owned(),
            start: says.find("The").unwrap_or(0),
            older: false,
        })];
        let told = Shows {
            found: &named,
            ..told
        };
        let (rows, _) = drawn(80, 24, &told);
        let cut = "did weighing in the long way\u{2026}  The gate's hinges";
        assert_eq!(
            rows[17].trim(),
            cut,
            "a long name keeps to half the preview"
        );
        let none = Shows {
            found: &[],
            all: 0,
            ..shows
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "no cell's lines have come from the node");
        let typed = Shows {
            typed: "lanes",
            all: 5,
            ..none
        };
        let (rows, _) = drawn(80, 24, &typed);
        assert_eq!(rows[6].trim(), "no cell says that");
        // With no line listed, that none says a word isn't known.
        let unread = Shows { all: 0, ..typed };
        let (rows, _) = drawn(80, 24, &unread);
        assert_eq!(rows[6].trim(), "no cell's lines have come from the node");
    }

    #[test]
    fn the_list_a_level_out_names_each_list_a_level_in_with_how_many_rows_it_holds() {
        let holds = |lists: Lists| match lists {
            Lists::Needing => 2,
            Lists::Changed => 7,
            Lists::Quests => 3,
            Lists::Receptors => 4,
            Lists::Said => 5,
            Lists::Outline => 6,
            Lists::Search => 9,
            Lists::Keys => 124,
            Lists::Buffers => 8,
            Lists::Looks => 11,
            _ => 1012,
        };
        let each = [
            Found::List(Lists::Cells, 1012),
            Found::List(Lists::Needing, 2),
            Found::List(Lists::Changed, 7),
            Found::List(Lists::Quests, 3),
            Found::List(Lists::Receptors, 4),
            Found::List(Lists::Said, 5),
            Found::List(Lists::Outline, 6),
            Found::List(Lists::Search, 9),
            Found::List(Lists::Keys, 124),
            Found::List(Lists::Buffers, 8),
            Found::List(Lists::Looks, 11),
        ];
        assert_eq!(lists("", holds), each);
        assert_eq!(lists("NEED  you", holds), each[1..2]);
        assert_eq!(lists("cells lanes", holds), [], "a word no title holds");
        let shows = Shows {
            lists: Lists::All,
            all: 11,
            ..resting(&each, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        // Sixty across: its title and count, then a row for each list
        // with no mark, and under them what the chosen one holds.
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        assert_eq!(rows[3].trim(), across("Ostiole", "11 of 11"));
        assert_eq!(rows[6].trim(), across("Cells", "1,012"));
        assert_eq!(rows[7].trim(), across("Needs you", "2"));
        assert_eq!(rows[8].trim(), across("Changed", "7"));
        assert_eq!(rows[9].trim(), across("Quests", "3"));
        assert_eq!(rows[10].trim(), across("Receptors", "4"));
        assert_eq!(rows[11].trim(), across("Said", "5"));
        assert_eq!(rows[12].trim(), across("Outline", "6"));
        assert_eq!(rows[14].trim(), "Needs you");
        assert_eq!(
            rows[15].trim(),
            "the cells that wait on you, and what each asks"
        );
        // A window with room for a tenth row lists the last three.
        let (tall, _) = drawn(80, 30, &shows);
        let named = |row: &String| row.trim() == across("Search", "9");
        let search = tall.iter().position(named);
        assert!(search.is_some(), "the search isn't named: {tall:#?}");
        let keys = search.map(|at| tall[at + 1].trim());
        assert_eq!(keys, Some(across("Keys", "124").as_str()), "{tall:#?}");
        let last = search.map(|at| tall[at + 2].trim());
        assert_eq!(last, Some(across("Buffers", "8").as_str()), "{tall:#?}");
        let none = Shows {
            typed: "lanes",
            found: &[],
            ..shows
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "nothing answers that");
    }

    #[test]
    fn a_buffer_s_row_says_its_number_before_its_name_each_number_ending_in_one_column() {
        let found = [
            Found::Cell(cell("GATE01", "Gate on a Room", Standing::Quiet)),
            Found::Cell(cell("MIRROR", "The Mirror Builds", Standing::Quiet)),
        ];
        let numbered = [
            ("GATE01".to_owned(), "9 #h".to_owned()),
            ("MIRROR".to_owned(), "10 %a".to_owned()),
        ];
        let shows = Shows {
            lists: Lists::Buffers,
            numbered: &numbered,
            all: 2,
            ..resting(&found, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        let row = |name: &str| {
            let found = rows.iter().find(|row| row.contains(name));
            found.cloned().unwrap_or_default()
        };
        let (gate, mirror) = (row("Gate on a Room"), row("The Mirror Builds"));
        // A square between what's said and the name, and the shorter
        // number set in a square so both end in the one column.
        assert!(gate.contains("  9 #h Gate on a Room"), "{gate:?}");
        assert!(mirror.contains(" 10 %a The Mirror Builds"), "{mirror:?}");
        assert_eq!(gate.find("#h"), mirror.find("%a"), "{gate:?} {mirror:?}");
        // A row the float was given no number for says none.
        let one = Shows {
            numbered: &numbered[1..],
            ..shows
        };
        let (rows, _) = drawn(80, 24, &one);
        let gate = rows.iter().find(|row| row.contains("Gate on a Room"));
        let gate = gate.cloned().unwrap_or_default();
        assert!(!gate.contains("#h"), "{gate:?} says a number");
    }

    #[test]
    fn a_quest_is_a_row_by_its_worst_cell_and_its_cells_are_titled_by_its_name() {
        let working = |address: &str, name: &str, standing: Standing| Cell {
            quest: "QEST-A".to_owned(),
            ..cell(address, name, standing)
        };
        let cells = [
            working("MIRROR", "The Mirror Builds", Standing::NeedsYou),
            working("GATE01", "Gate on a Room", Standing::Stuck),
            working("GATE02", "Gate on a Room", Standing::Moving),
            working("GATE03", "Gate on a Room", Standing::Quiet),
        ];
        let quest = Quest {
            id: "QEST-A".to_owned(),
            name: "Gate on a Room".to_owned(),
            cells: cells.to_vec(),
        };
        let found = [Found::Quest(quest)];
        let shows = Shows {
            lists: Lists::Quests,
            all: 1,
            chosen: 0,
            ..resting(&found, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        // Its row is marked as its worst cell stands and ends in how
        // many cells it has; its preview says that standing and its
        // id, and then the first three of its cells.
        assert_eq!(rows[3].trim(), format!("Quests{}1 of 1", " ".repeat(48)));
        assert_eq!(
            rows[6].trim(),
            format!("W Gate on a Room{}4", " ".repeat(43))
        );
        let said: Vec<&str> = rows[14..20].iter().map(|row| row.trim()).collect();
        assert_eq!(
            said,
            [
                "Gate on a Room",
                "W needs you \u{b7} QEST-A",
                "",
                "W The Mirror Builds",
                "! Gate on a Room",
                "~ Gate on a Room",
            ]
        );
        assert_eq!(rows[20].trim(), "", "a fourth cell under the preview");
        // A level in, its cells are titled by its name.
        let within: Vec<Found> = cells.iter().cloned().map(Found::Cell).collect();
        let shows = Shows {
            lists: Lists::Quest,
            quest: Some("Gate on a Room"),
            all: 4,
            ..resting(&within, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        assert_eq!(
            rows[3].trim(),
            format!("Gate on a Room{}4 of 4", " ".repeat(40))
        );
        assert_eq!(
            rows[6].trim(),
            format!("W The Mirror Builds{}MIRROR", " ".repeat(35))
        );
        // A name longer than the row is cut for the count after it.
        let long = "A Quest Whose Cells Go by a Name Longer Than the Row It Is Titled In";
        let wordy = Shows {
            quest: Some(long),
            ..shows
        };
        let (rows, _) = drawn(80, 24, &wordy);
        let titled = rows[3].trim();
        assert!(
            titled.starts_with("A Quest Whose Cells Go by a Name") && titled.ends_with("  4 of 4"),
            "a long name took the count's squares: {titled}"
        );
        let none = Shows {
            found: &[],
            ..shows
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "no cell works on it now");
        // A word looked for before the node lists what the cells say
        // was looked for in what they go by alone, and is said so.
        let unread = Shows {
            typed: "log",
            unread: true,
            ..none
        };
        let (rows, _) = drawn(80, 24, &unread);
        let said = "no cell goes by that; no lines have come";
        assert_eq!(rows[6].trim(), said, "a word before the lines came");
        let read = Shows {
            unread: false,
            ..unread
        };
        let (rows, _) = drawn(80, 24, &read);
        assert_eq!(rows[6].trim(), "no cell answers that", "the lines read");
        let none = Shows {
            lists: Lists::Quests,
            ..none
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "no cell says its quest");
        let typed = Shows {
            typed: "harbour",
            ..none
        };
        let (rows, _) = drawn(80, 24, &typed);
        assert_eq!(rows[6].trim(), "no quest answers that");
    }

    #[test]
    fn a_receptor_is_a_row_by_how_it_stands_and_what_it_brought_in_today() {
        let sensing = |name: &str, state: State, counts: Option<Counts>| Receptor {
            name: name.to_owned(),
            machine: "kestrel".to_owned(),
            state,
            counts,
            wanted: counts.map(|counts| counts.hour),
        };
        let brought = |hour, today, addressed| {
            Some(Counts {
                hour,
                today,
                addressed,
            })
        };
        let found = [
            Found::Receptor(sensing("mail@kestrel", State::Failing, brought(0, 5, 1))),
            Found::Receptor(sensing("slack@kestrel", State::Reading, brought(2, 12, 3))),
            Found::Receptor(sensing("calls@kestrel", State::Unheard, None)),
        ];
        let shows = Shows {
            lists: Lists::Receptors,
            all: 3,
            chosen: 1,
            ..resting(&found, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        // Each row is marked as a cell that stands so is, and ends in
        // what it brought in today; one with no counts says how it
        // stands there. This theme has no mark for one that said no
        // state; Joel's marks it as a quiet one.
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        assert_eq!(rows[3].trim(), across("Receptors", "3 of 3"));
        assert_eq!(
            rows[6].trim(),
            across("! mail@kestrel", "5 today, 1 to you")
        );
        assert_eq!(
            rows[7].trim(),
            across("~ slack@kestrel", "12 today, 3 to you")
        );
        assert_eq!(rows[8].trim(), across("calls@kestrel", "unheard"));
        // The preview says how the chosen one stands and its machine,
        // then its counts and what is wanted of it, and nothing read.
        let said: Vec<&str> = rows[14..20].iter().map(|row| row.trim()).collect();
        assert_eq!(
            said,
            [
                "slack@kestrel",
                "~ reading \u{b7} kestrel",
                "",
                "today      12, 3 to you",
                "this hour  2",
                "wanted     2 units",
            ]
        );
        let unheard = Shows { chosen: 2, ..shows };
        let (rows, _) = drawn(80, 24, &unheard);
        let said: Vec<&str> = rows[14..18].iter().map(|row| row.trim()).collect();
        assert_eq!(said, ["calls@kestrel", "unheard \u{b7} kestrel", "", ""]);
        let none = Shows {
            found: &[],
            ..shows
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "the node says no receptor");
        let typed = Shows {
            typed: "pager",
            ..none
        };
        let (rows, _) = drawn(80, 24, &typed);
        assert_eq!(rows[6].trim(), "no receptor answers that");
    }

    #[test]
    fn something_he_said_is_a_row_of_his_words_and_the_preview_says_them_whole() {
        let long = "rebuild the mirror on a room, then say which rooms hold it and which \
            link each of them takes, and stop before anything is merged so that I can read \
            what you found and decide which of them is kept";
        let spoke = |talk: &str, to: &str, text: &str, minute: u8, marks: Value| {
            let mut record = json!({"key": format!("said:{talk}"), "address": to,
                "text": text, "at": format!("2026-12-08T11:{minute:02}:00Z")});
            for (field, marked) in marks.as_object().into_iter().flatten() {
                record[field] = marked.clone();
            }
            record
        };
        let records = [
            spoke("t1", "MIRROR", long, 58, json!({"taken_up": "11:58"})),
            spoke(
                "t2",
                "GATE01",
                "open the gate",
                30,
                json!({"failed": {"why": "no turn"}}),
            ),
            spoke("t3", "MIRROR", "thanks", 0, json!({"answered": "11:02"})),
        ];
        let keyed = records.iter();
        let keyed = keyed.map(|record| (record["key"].as_str().unwrap_or(""), record));
        // Noon on that day, in seconds since 1970.
        let talks = crate::talks::among(keyed, 1_796_731_200, |address| {
            (address == "MIRROR").then(|| "The Mirror Builds".to_owned())
        });
        let found: Vec<Found> = talks.into_iter().map(Found::Said).collect();
        let shows = Shows {
            lists: Lists::Said,
            all: 3,
            chosen: 0,
            ..resting(&found, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        // Each row is marked by what became of it, and is his words
        // cut to leave how long ago he said them and the cell they
        // went to, by its name where the node holds it.
        let row = |at: usize| rows[at].trim().to_owned();
        assert_eq!(rows[3].trim().len(), 60, "the title and its count");
        assert_eq!(
            row(6),
            "~ rebuild the mirror on a room,\u{2026}    2 min  The Mirror Builds"
        );
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        assert_eq!(row(7), across("! open the gate", "30 min  GATE01"));
        assert_eq!(row(8), across("# thanks", "1 h  The Mirror Builds"));
        // The preview says where the chosen one went and what became
        // of it, then his words whole, as far as three lines hold.
        let said: Vec<&str> = rows[14..20].iter().map(|row| row.trim()).collect();
        assert_eq!(
            said,
            [
                "The Mirror Builds",
                "~ taken up \u{b7} MIRROR",
                "",
                "rebuild the mirror on a room, then say which rooms hold it",
                "and which link each of them takes, and stop before anything",
                "is merged so that I can read what you found and decide\u{2026}",
            ]
        );
        // One that failed says why before them.
        let failed = Shows { chosen: 1, ..shows };
        let (rows, _) = drawn(80, 24, &failed);
        let said: Vec<&str> = rows[14..19].iter().map(|row| row.trim()).collect();
        let stood = "! failed \u{b7} GATE01";
        assert_eq!(said, ["GATE01", stood, "", "no turn", "open the gate"]);
        let none = Shows {
            found: &[],
            ..shows
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "nothing you said has come from the node");
        let typed = Shows {
            typed: "pager",
            ..none
        };
        let (rows, _) = drawn(80, 24, &typed);
        assert_eq!(rows[6].trim(), "nothing you said answers that");
    }

    #[test]
    fn a_look_is_a_row_of_what_it_is_and_its_cell_and_its_preview_says_what_it_points_at() {
        let pull = "https://git.example/tern/nest/pull/12";
        let wanting = |id: &str, minute: u8, look: Value| {
            json!({"key": format!("session:{id}"), "wants": {"ask": {"look": look},
                "since": format!("2026-12-08T11:{minute:02}:00Z")}})
        };
        let words = "# The plan\n\nfirst the mirror\nthen the gate\nand last the rooms\n";
        let mut picks = wanting(
            "s3",
            0,
            json!({"title": "Keep the old bar?", "target": pull}),
        );
        picks["wants"]["ask"]["choices"] = json!([{"value": "keep"}, {"value": "drop"}]);
        let sessions = [
            wanting(
                "s1",
                58,
                json!({"title": "Mirror rebuilt", "kind": "pr", "target": pull}),
            ),
            wanting(
                "s2",
                30,
                json!({"title": "The plan", "kind": "file", "cut": true,
                "target": "/work/plan.md", "text": words}),
            ),
            picks,
        ];
        // Noon on that day, in seconds since 1970.
        let looks = crate::looks::among(&sessions, 1_796_731_200, |id| {
            (id == "s1").then(|| ("MIRROR".to_owned(), "The Mirror Builds".to_owned()))
        });
        let found: Vec<Found> = looks.into_iter().map(Found::Look).collect();
        let shows = Shows {
            lists: Lists::Looks,
            all: 3,
            chosen: 0,
            ..resting(&found, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        // Each row is what the look is, marked as what waits on him
        // is, and ends in how long it has: the cell that wants it is
        // the side's to say, so a title has the row.
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        let row = |at: usize| rows[at].trim().to_owned();
        assert_eq!(row(6), across("W Mirror rebuilt", "2 min"));
        assert_eq!(row(7), across("W The plan", "30 min"));
        assert_eq!(row(8), across("W Keep the old bar?", "1 h"));
        // The side says what the chosen one is, its kind and how
        // long it has stood, its cell, and the address it points at,
        // whole, where a preview stands: on the float's last six rows.
        let said = |shows: &Shows, top: usize| {
            let (rows, _) = drawn(80, 24, shows);
            assert_eq!(rows[top - 1].trim(), "", "no row of shade over the side");
            let said = rows[top..20].iter().map(|row| row.trim().to_owned());
            said.collect::<Vec<String>>()
        };
        let stood = "W pull request \u{b7} 2 min ago";
        let page = ["Mirror rebuilt", stood, "", "The Mirror Builds", pull, ""];
        assert_eq!(said(&shows, 14), page);
        // A file's goes on to the first of its lines that say
        // something, and says they're its start: more than six rows,
        // so it grows up into the rows the three looks leave empty.
        let file = Shows { chosen: 1, ..shows };
        let stood = "W file, its start \u{b7} 30 min ago";
        let lines = ["# The plan", "first the mirror", "then the gate"];
        let side = said(&file, 10);
        assert_eq!(
            side[..6],
            ["The plan", stood, "", "s2", "/work/plan.md", ""]
        );
        assert_eq!(side[6..9], lines);
        assert_eq!(side[9], "and last the rooms");
        // One that asks him to pick says so, where it's answered,
        // and each answer it offers on a row of its own.
        let asks = Shows { chosen: 2, ..shows };
        let stood = "W asks you to pick, in its cell \u{b7} 1 h ago";
        let picks = [
            "Keep the old bar?",
            stood,
            "",
            "keep",
            "drop",
            "",
            "s3",
            pull,
        ];
        assert_eq!(said(&asks, 12), picks);
        // What he copies of a look's row is what it points at.
        assert_eq!(reads(&found[0]), format!("Mirror rebuilt  {pull}"));
        let none = Shows {
            found: &[],
            ..shows
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "no look has come from the node");
        let typed = Shows {
            typed: "pager",
            ..none
        };
        let (rows, _) = drawn(80, 24, &typed);
        assert_eq!(rows[6].trim(), "no look answers that");
    }

    #[test]
    fn a_list_of_looks_has_the_float_s_width_until_half_of_it_holds_a_title() {
        let title = "The trunk's branches: 7,595 of them, and which of them are whose to prune";
        let look = json!({"id": "L1", "title": title, "kind": "page",
            "target": "https://tern.example/branches", "state": "waiting",
            "at": "2026-12-08T11:00:00Z"});
        let by = "A Session Whose Name Is as Long as the Names of His Sessions Are";
        let session = json!({"key": "session:s1", "presence": {"looks": [look]}});
        let looks = crate::looks::among(&[session], 1_796_731_200, |_| {
            Some(("TRUNK1".to_owned(), by.to_owned()))
        });
        let found: Vec<Found> = looks.into_iter().map(Found::Look).collect();
        let shows = Shows {
            lists: Lists::Looks,
            all: 1,
            chosen: 0,
            ..resting(&found, None)
        };
        // At the width of half his screen the list has the float's
        // whole width, so the row is the title whole and how long it
        // has waited, and the side under it names the session whole.
        assert_eq!(
            laid(140, 40, Lists::Looks).map(|laid| laid.list.0),
            Some(108)
        );
        let (rows, _) = drawn(140, 40, &shows);
        let row = rows[8].trim();
        assert!(
            row.starts_with(&format!("W {title}  ")) && row.ends_with("  1 h"),
            "a look's row at 140 squares was {row:?}"
        );
        assert!(
            !row.contains("A Session"),
            "the row named its session: {row:?}"
        );
        let side = rows[9..].iter().any(|row| row.trim() == by);
        assert!(
            side,
            "the side under the list didn't name the session whole: {rows:?}"
        );
        // A page of it is the rows the list has over its side.
        assert_eq!(page(140, 40, Lists::Looks), 20, "a page of looks");
        assert_eq!(page(140, 40, Lists::Cells), 27, "a page of cells");
        // Any other list that wide has its preview beside it still.
        assert_eq!(
            laid(140, 40, Lists::Cells).map(|laid| laid.list.0),
            Some(52)
        );
        // And a float whose half holds a title lays looks so too.
        assert_eq!(
            laid(260, 40, Lists::Looks).map(|laid| laid.list.0),
            Some(100)
        );
        let (rows, _) = drawn(260, 40, &shows);
        let row: String = rows[8].chars().take(128).collect();
        assert!(
            row.trim().starts_with(&format!("W {title}  ")) && row.trim().ends_with("  1 h"),
            "a look's row beside its side was {row:?}"
        );
    }

    #[test]
    fn a_look_s_side_has_the_float_s_rows_beside_the_list_and_says_how_many_more_under_it() {
        let pull = "https://git.example/tern/nest/pull/12";
        let look = json!({"id": "L7", "title": "The bar at narrow widths", "kind": "pr",
            "target": pull, "state": "waiting", "asks": true,
            "happened": "The bar keeps the branch.", "matters": "It showed the folder alone.",
            "act": "Try the Bar", "choices": [
                {"label": "Keep It", "description": "It stays as it is."},
                {"label": "Roll It Back", "description": "The old bar is back tonight."}]});
        let session = json!({"key": "session:s1", "presence": {"looks": [look]}});
        let looks = crate::looks::among(&[session], 1_796_731_200, |_| None);
        let found: Vec<Found> = looks.into_iter().map(Found::Look).collect();
        let shows = Shows {
            lists: Lists::Looks,
            all: 1,
            chosen: 0,
            ..resting(&found, None)
        };
        let whole = [
            "The bar at narrow widths",
            "W asks you to pick, in its cell",
            "",
            "The bar keeps the branch.",
            "It showed the folder alone.",
            "",
            "Return: Try the Bar",
            "",
            "Keep It",
            "It stays as it is.",
            "Roll It Back",
            "The old bar is back tonight.",
            "",
            "s1",
            pull,
        ];
        // Beside the list it starts on the title's row, as a
        // preview does, and has every row of the float under that.
        let (rows, _) = drawn(260, 24, &shows);
        let beside = |row: &String| row.chars().skip(132).collect::<String>().trim().to_owned();
        let side: Vec<String> = rows[3..18].iter().map(beside).collect();
        assert_eq!(side, whole);
        // Under a list of one row it has the twelve rows from the
        // row of shade under that one to the float's foot, so its
        // last says how many more lines there are.
        let (rows, _) = drawn(80, 24, &shows);
        let side: Vec<String> = rows[8..20]
            .iter()
            .map(|row| row.trim().to_owned())
            .collect();
        assert_eq!(rows[7].trim(), "", "no row of shade over the side");
        assert_eq!(side[..11], whole[..11]);
        assert_eq!(side[11], "4 more lines");
        // A level in, the side is the look's still, but for what
        // Return does on the row he is on.
        let Some(Found::Look(look)) = found.first() else {
            panic!("the look is listed");
        };
        let within = crate::looks::offers::listed(look, "").into_iter();
        let within: Vec<Found> = within.map(Found::Offer).collect();
        let on = |chosen: usize| {
            let shows = Shows {
                lists: Lists::Look,
                all: within.len(),
                chosen,
                ..resting(&within, None)
            };
            let (rows, _) = drawn(260, 24, &shows);
            rows[3..18].iter().map(beside).collect::<Vec<String>>()
        };
        assert_eq!(on(0), whole, "the row that opens it");
        assert_eq!(on(2)[6], "Return: pick \"Roll It Back\"");
        assert_eq!(on(2)[7..], whole[7..]);
    }

    /// What a finder shows of cells that need him, each asking what
    /// `asks` says, at rest on the first.
    fn wanting<'a>(found: &'a [Found], asks: &'a [(String, String)]) -> Shows<'a> {
        Shows {
            lists: Lists::Needing,
            asks,
            all: found.len(),
            chosen: 0,
            ..resting(found, None)
        }
    }

    #[test]
    fn a_cell_that_needs_him_says_what_it_asks_after_its_name_where_there_s_room() {
        let found: Vec<Found> = rows("").into_iter().take(2).collect();
        let pair = |address: &str, said: &str| (address.to_owned(), said.to_owned());
        let asks = [
            pair("ROOMS2", "Say which rooms"),
            pair(
                "MIRROR",
                "Which mirror do I build first:\nthe left one or the right one?",
            ),
        ];
        let waited = [pair("MIRROR", "2 h")];
        let shows = Shows {
            waited: &waited,
            ..wanting(&found, &asks)
        };
        let (rows, _) = drawn(80, 24, &shows);
        assert_eq!(rows[3].trim(), format!("Needs you{}2 of 2", " ".repeat(45)));
        // Each ask starts at one column, two squares past the longer
        // name, and is cut at a whole word short of the wait.
        assert_eq!(
            rows[6].trim(),
            format!(
                "W Keys for Rooms     Say which rooms{}ROOMS2",
                " ".repeat(18)
            )
        );
        assert_eq!(
            rows[7].trim(),
            "W The Mirror Builds  Which mirror do I build first:\u{2026}     2 h",
            "a cut ask kept its row's address, which the preview says"
        );
        // A row with no room for eight squares of it says the name
        // alone, as the list of every cell does.
        let (rows, _) = drawn(34, 11, &shows);
        assert_eq!(rows[5].trim(), "W Keys for Rooms    ROOMS2");
        assert_eq!(rows[6].trim(), "W The Mirror Builds    2 h");
        // A name longer than twenty-four squares is cut to them, so
        // what its cell asks is still said.
        let long = cell(
            "LONG01",
            "A Cell Whose Name Runs On and On Past Its Room",
            Standing::NeedsYou,
        );
        let found = [Found::Cell(long)];
        let asks = [pair("LONG01", "Merge it?")];
        let (rows, _) = drawn(80, 24, &wanting(&found, &asks));
        assert_eq!(
            rows[6].trim(),
            format!(
                "W A Cell Whose Name Runs\u{2026}   Merge it?{}LONG01",
                " ".repeat(17)
            )
        );
        // An ask of nothing but blanks is no ask: the name is whole.
        let asks = [pair("LONG01", " \n")];
        let (rows, _) = drawn(80, 24, &wanting(&found, &asks));
        let whole = "W A Cell Whose Name Runs On and On Past Its Room  ";
        assert!(rows[6].trim().starts_with(whole), "{:?}", rows[6]);
    }

    #[test]
    fn a_list_of_what_needs_him_with_nothing_in_it_says_so_until_he_types() {
        let none = wanting(&[], &[]);
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "no cell needs you");
        let typed = Shows {
            typed: "mirror",
            ..none
        };
        let (rows, _) = drawn(80, 24, &typed);
        assert_eq!(rows[6].trim(), "no cell answers that");
    }

    #[test]
    fn a_key_is_a_row_set_in_under_its_place_and_its_preview_says_it_whole() {
        let found: Vec<Found> = help::answering("").into_iter().map(Found::Help).collect();
        let all = found.len();
        let shows = Shows {
            lists: Lists::Keys,
            all,
            chosen: 1,
            ..resting(&found, None)
        };
        let (rows, _) = drawn(80, 24, &shows);
        let across = |words: &str, end: &str| {
            let gap = " ".repeat(60 - words.len() - end.len());
            format!("{words}{gap}{end}")
        };
        assert_eq!(rows[3].trim(), across("Keys", &format!("{all} of {all}")));
        // A place ends in how many keys are listed under it, and a
        // key is set in under it: its chord, then what it does, each
        // row's from one column.
        assert_eq!(rows[6].trim(), across("While the cell has the keys", "6"));
        let leaves = "Escape         Take the keys from the cell";
        assert_eq!(rows[7].trim(), leaves);
        let next = "Alt+n          Take the keys and open the next cell that\u{2026}";
        assert_eq!(
            rows[9].trim(),
            next,
            "a long one is cut at the float's edge"
        );
        let inset = |row: &str| row.len() - row.trim_start().len();
        assert_eq!(inset(&rows[7]), inset(&rows[6]) + 2, "a key isn't set in");
        // The place after it opens the page after this one.
        let (paged, _) = drawn(80, 24, &Shows { chosen: 7, ..shows });
        assert!(paged[6].trim().starts_with("In Normal  "), "{:?}", paged[6]);
        // The preview says a key by its chord, where it works and
        // what it does, and a place by how many keys it lists.
        let said: Vec<&str> = rows[14..18].iter().map(|row| row.trim()).collect();
        let place = "while the cell has the keys";
        assert_eq!(said, ["Escape", place, "", "Take the keys from the cell"]);
        let (rows, _) = drawn(80, 24, &Shows { chosen: 0, ..shows });
        let said: Vec<&str> = rows[14..17].iter().map(|row| row.trim()).collect();
        assert_eq!(said, ["While the cell has the keys", "6 keys", ""]);
        // One key under a place is counted as one, and a word no
        // key holds is said to find none.
        let one = help::answering("ctrl+\\ ctrl+n");
        let one: Vec<Found> = one.into_iter().map(Found::Help).collect();
        let alone = Shows {
            typed: "ctrl+\\ ctrl+n",
            found: &one,
            chosen: 0,
            ..shows
        };
        let (rows, _) = drawn(80, 24, &alone);
        assert_eq!(rows[3].trim(), across("Keys", &format!("2 of {all}")));
        assert_eq!(rows[15].trim(), "1 key");
        let none = Shows {
            typed: "no key says this",
            found: &[],
            ..alone
        };
        let (rows, _) = drawn(80, 24, &none);
        assert_eq!(rows[6].trim(), "no key answers that");
        // A key at a page's head stands under no row of its place's,
        // and ends in where it works; the next row doesn't.
        let (rows, _) = drawn(
            80,
            24,
            &Shows {
                chosen: 15,
                ..shows
            },
        );
        let head = rows[6].trim();
        assert!(
            head.starts_with("g I  ") && head.ends_with("  in Normal"),
            "{head:?}"
        );
        assert!(!rows[7].contains("in Normal"), "{:?}", rows[7]);
        // What a key does is cut on its row and said whole beside it.
        let long = "stop typing in the finder";
        let cancels = |found: &Found| matches!(found, Found::Help(row) if row.says.contains(long));
        let chosen = found.iter().position(cancels).expect("Escape is listed");
        let (rows, _) = drawn(80, 24, &Shows { chosen, ..shows });
        let row = rows[6 + chosen % 7].trim();
        assert!(
            row.starts_with("Escape  ") && !row.contains(long),
            "{row:?}"
        );
        let said = rows[17..20].iter().map(|row| row.trim());
        let said = said.collect::<Vec<&str>>().join(" ");
        assert!(said.trim_end().ends_with(long), "it isn't whole: {said:?}");
    }

    #[test]
    fn a_count_is_read_with_its_thousands_apart() {
        assert_eq!(
            [0, 9, 999, 1000, 1012, 123_456, 1_000_000].map(counted),
            ["0", "9", "999", "1,000", "1,012", "123,456", "1,000,000"]
        );
    }
}
