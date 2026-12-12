//! The command line, as Vim's: `:` in normal or over the finder's list
//! opens it, a name is typed and Return runs what's named. A command
//! Vim has keeps Vim's name, short form and meaning, and is named by
//! anything from its short form to its whole name, as `:q` and `:quit`
//! are one command there and `:qx` is none. The cells he opened are
//! to the portal what buffers are to his editor, so the commands that
//! list his buffers, go from one to another and take one off the list
//! do so with those (`crate::buffers`); every cell the node holds is
//! what files are, so `:e` opens any of them and `:Explore` lists
//! them all. Tab and the keys his editor's menu takes go through what
//! could finish the line, each written on it in its turn, and Up,
//! Down and on an empty line Ctrl+P and Ctrl+N go through the lines
//! he ran before (history.rs). While a command is typed the status
//! line says nothing of the commands: what could finish the line is
//! in the menu over it alone (suggests.rs), and the line's right
//! says what it says in Normal (Joel, 2026-12-11: "i don't like how
//! we have the shortlist of commands whenever in Ex mode").
//!
//! Long because the line's keys are tested here beside them, a press
//! at a time.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Counted, Does, Mode, Modes, Motion, Move, Pressed, Seek, Step, caret, parts};

/// What a command does once it's run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Runs {
    /// Closes the window, or the finder whose list it's named over.
    Closes,
    /// Puts out what a search lit.
    Unlights,
    /// Lists the buffers, as `:ls` does: the finder's list of them,
    /// the keys its own.
    Lists,
    /// Opens the buffer named after it, as `:b` goes to a buffer.
    Opens,
    /// Opens the next buffer by number, or the one before, as `:bn`
    /// and `:bp` go round his buffers.
    Steps { back: bool },
    /// Opens the first buffer, or the last, as `:bf` and `:bl` do.
    Ends { last: bool },
    /// Takes the buffer named after it off the list, or the one
    /// shown, as `:bd` does, and leaves its cell running.
    Unlists,
    /// Opens the cell named after it, a buffer or not, as `:e` opens
    /// any file.
    Edits,
    /// Lists every cell, as `:Explore` lists a folder: the finder's
    /// list of them, the keys its own.
    Browses,
    /// Lists the portal's own keys, as `:help` opens his editor's
    /// help: the finder's list of them, the keys its own.
    Helps,
    /// Starts new work in a cell of its own, from the words after
    /// it: no command of Vim's, so it's named as a command of his
    /// own is there, by a capital, and by its whole word in small
    /// letters, which names nothing in his editor.
    Sprouts,
    /// Shows the record of the session shown in its cell's place,
    /// from the talk's first word: no command of Vim's, so it's
    /// named by a capital as a command of his own is there.
    Records,
    /// Lists what cells point him at, the finder's list of them,
    /// the keys its own: no command of Vim's, so it's named by a
    /// capital as a command of his own is there.
    Looks,
    /// Shows what the row under the bar has told him, the oldest
    /// first, as `:messages` shows what his editor has.
    Messages,
    /// Starts the portal installed now in this window's place, on
    /// the cell shown, as `:restart` starts his editor again.
    Restarts,
}

/// A command the line knows.
pub(super) struct Known {
    pub(super) whole: &'static str,
    /// The fewest letters that name it: Vim's own short form, written
    /// here and never worked out, so a command added changes what no
    /// other's letters mean.
    short: &'static str,
    /// What the menu says it does.
    says: &'static str,
    runs: Runs,
}

impl Known {
    /// Whether a name is this command's: its short form, its whole
    /// name, or anything between the two.
    fn named_by(&self, name: &str) -> bool {
        self.whole.starts_with(name) && name.starts_with(self.short)
    }
}

impl Known {
    /// What a menu says it does. Over the finder's list the one
    /// that closes says it closes the finder, since the same words
    /// in normal close the window.
    pub(super) fn does(&self, over: bool) -> String {
        let the_finder = if over && self.runs == Runs::Closes {
            " the finder"
        } else {
            ""
        };
        format!("{}{the_finder}", self.says)
    }
}

const fn known(whole: &'static str, short: &'static str, says: &'static str, runs: Runs) -> Known {
    Known {
        whole,
        short,
        says,
        runs,
    }
}

/// The commands the command line knows, in the order its menu lists
/// them. Two that do one thing are Vim's two names for it, and the
/// menu lists the first alone.
const COMMANDS: [Known; 22] = [
    known("quit", "q", "closes", Runs::Closes),
    known("nohlsearch", "noh", "unlights", Runs::Unlights),
    known("ls", "ls", "lists", Runs::Lists),
    known("buffer", "b", "opens", Runs::Opens),
    known("bnext", "bn", "next", Runs::Steps { back: false }),
    known("bprevious", "bp", "before", Runs::Steps { back: true }),
    known("bNext", "bN", "before", Runs::Steps { back: true }),
    known("bfirst", "bf", "first", Runs::Ends { last: false }),
    known("brewind", "br", "first", Runs::Ends { last: false }),
    known("blast", "bl", "last", Runs::Ends { last: true }),
    known("bdelete", "bd", "unlists", Runs::Unlists),
    known("edit", "e", "opens any", Runs::Edits),
    known("Explore", "Ex", "browses", Runs::Browses),
    known("buffers", "buffers", "lists", Runs::Lists),
    known("files", "files", "lists", Runs::Lists),
    known("help", "h", "lists keys", Runs::Helps),
    known("messages", "mes", "shows past notes", Runs::Messages),
    known("restart", "rest", "starts it again", Runs::Restarts),
    known("Sprout", "Sp", "sprouts", Runs::Sprouts),
    known("sprout", "sprout", "sprouts", Runs::Sprouts),
    known("Record", "Rec", "shows history", Runs::Records),
    known("Looks", "Lo", "lists looks", Runs::Looks),
];

/// What names the folder or place new work begins in, before its
/// words, as `++enc=` names an encoding before a file's name there.
pub(super) const IN: &str = "++in=";

/// The buffer's number that what's typed after a command is, where
/// it is one and nothing else: digits alone, as `:b 3` names one.
fn numbered(after: &str) -> Option<u32> {
    let digits = !after.is_empty() && after.bytes().all(|byte| byte.is_ascii_digit());
    after.parse().ok().filter(|_| digits)
}

/// How many lines on a line that is `+` or `-` and a number goes,
/// back where it's less than none: alone the sign is one line, as
/// `:+` and `:-` are in his editor. None of them is not said here.
fn stepped(line: &str) -> Option<i32> {
    let (back, by) = match (line.strip_prefix('+'), line.strip_prefix('-')) {
        (Some(by), _) => (false, by),
        (_, Some(by)) => (true, by),
        (None, None) => return None,
    };
    let digits = by.bytes().all(|byte| byte.is_ascii_digit());
    let by = if by.is_empty() {
        Ok(1)
    } else {
        by.parse::<i32>()
    };
    let by = digits
        .then(|| by.unwrap_or(i32::MAX))
        .filter(|by| *by > 0)?;
    Some(if back { -by } else { by })
}

/// Where a line that names a line goes, as it does in his editor.
/// A number alone is the line of that number and `$` alone the
/// last, which is where a count before `G`, and `G` alone, go; a
/// sign and a number is that many lines on or back, as a count
/// before `j` or `k` goes; and of two with a comma between, the
/// lower first, it is the second. Over a list each is its row, as
/// those keys are there. Nought is the first, as his editor takes
/// it, and a number past any there could be is one past the last,
/// which is the last.
fn lined(line: &str, over: bool) -> Option<Does> {
    if let Some(by) = stepped(line) {
        let goes = if by < 0 { Motion::Up } else { Motion::Down };
        let gone = Does::Go(goes, by.unsigned_abs());
        return Some(if over {
            Does::Choose(Step::By(by))
        } else {
            gone
        });
    }
    let figure = |text: &str| {
        let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        digits.then(|| text.parse().unwrap_or(u32::MAX))
    };
    let line = match line.split_once(',') {
        Some((from, to)) => {
            let (from, to) = (figure(from.trim())?, to.trim());
            // What isn't a number is read below, as it is alone.
            figure(to).is_none_or(|to| from <= to).then_some(to)?
        }
        None => line,
    };
    let number = figure(line).map(|number: u32| number.max(1));
    match (number, over) {
        (Some(number), true) => Some(Does::Choose(Step::Row(number))),
        (Some(number), false) => Some(Does::Scroll(Move::Line(number))),
        (None, true) if line == "$" => Some(Does::Choose(Step::By(i32::MAX))),
        (None, false) if line == "$" => Some(Does::Scroll(Move::Bottom)),
        (None, _) => None,
    }
}

/// The zone the words of new work open with, where they do: two
/// slashes and a path of plain letters, as a checkout's manifest
/// names one and the node's `--in` takes one. He says the zone as
/// he says the work (Joel, 11 December 2026, typed a zone first
/// after `:Sprout` and was asked for a place), so it is where the
/// work begins and the words stay whole.
pub(super) fn zone(words: &str) -> Option<&str> {
    let first = words.split(' ').next()?;
    let path = first.strip_prefix("//")?;
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "-_./".contains(letter);
    let named = !path.is_empty() && !path.starts_with('/') && path.chars().all(plain);
    named.then_some(first)
}

/// The folder of his home the words of new work open with, where
/// they do: a `~`, a slash and what follows, as his shell names
/// one. He says the folder first as he says a zone, with nothing
/// before it to remember (Joel, 11 December 2026: "i didn't type
/// in=, i would never be able to remember that"), so it is where
/// the work begins and the words stay whole. A slash alone opens
/// none: a word of the work may open with one.
pub(super) fn homed(words: &str) -> Option<&str> {
    let first = words.split(' ').next()?;
    let below = first.strip_prefix("~/")?;
    (!below.is_empty()).then_some(first)
}

/// What's typed after the command that starts new work, as far as
/// `before` goes, where that is the command it names: the place a
/// line names comes first there, which Tab finishes (placed.rs).
/// A `!` on the command is no part of what follows it.
pub(super) fn sprouting(before: &str) -> Option<&str> {
    let (name, rest) = split(before.trim_start());
    let named = COMMANDS.iter().find(|known| known.named_by(name))?;
    let after = rest.strip_prefix('!').unwrap_or(rest).strip_prefix(' ')?;
    (named.runs == Runs::Sprouts).then(|| after.trim_start())
}

/// New work as typed after the command: the folder or place named
/// first by `++in=`, where one is, or the zone or the folder of
/// his home the words open with, and the words, whole. None where no words say the work,
/// or what names the place names nothing.
fn sprout(after: &str) -> Option<Does> {
    let (place, words) = match after.strip_prefix(IN) {
        Some(named) => {
            let (place, words) = named.split_once(' ')?;
            (Some(place).filter(|place| !place.is_empty()), words.trim())
        }
        None => (zone(after).or_else(|| homed(after)), after),
    };
    // What names a place names one, or the line is none of his.
    let unplaced = after.starts_with(IN) && place.is_none();
    (!words.is_empty() && !unplaced).then(|| Does::Sprout {
        words: words.to_owned(),
        place: place.map(str::to_owned),
    })
}

/// What the menu's keys are going through on the command line, as his
/// editor's completion does: each press writes the next on the line.
#[derive(Debug)]
pub(super) struct Completing {
    /// What was typed before the first was written, which Ctrl+E
    /// puts back and the menu over the line lights in each.
    pub(super) typed: String,
    /// How far into each line written the word being finished
    /// begins: what the menu over the line lists each by.
    pub(super) from: usize,
    /// How much of each line written, at its end, stood after the
    /// caret as the first was written, and stands there still.
    pub(super) tail: usize,
    pub(super) offered: Vec<Offer>,
    pub(super) at: usize,
}

/// One of what could finish the line.
#[derive(Debug)]
pub(super) struct Offer {
    /// What it writes on the line in its turn.
    pub(super) writes: String,
    /// What the line's right says while it's the one written, which
    /// is nothing for a command's name: the menu over the line has
    /// it chosen.
    pub(super) says: Vec<String>,
    /// What the menu over the line says of it, after its word.
    pub(super) about: String,
}

/// The commands a name so far could come to be, each thing the line
/// can do once, by the first of Vim's names for it.
pub(super) fn could(name: &str) -> Vec<&'static Known> {
    let mut listed: Vec<&'static Known> = Vec::new();
    for known in &COMMANDS {
        let new = listed.iter().all(|other| other.runs != known.runs);
        if new && known.whole.starts_with(name) {
            listed.push(known);
        }
    }
    listed
}

/// The count a line opens with and what follows it, where it opens
/// with figures, as `:3b` and `:3 b` do. A count past any there
/// could be is one no buffer has.
fn counted(line: &str) -> Option<(u32, &str)> {
    let after = line.trim_start_matches(|figure: char| figure.is_ascii_digit());
    let count = &line[..line.len() - after.len()];
    (!count.is_empty()).then(|| (count.parse().unwrap_or(u32::MAX), after.trim_start()))
}

/// A line in its two parts: the command's name, which is its letters,
/// and whatever follows them.
pub(super) fn split(line: &str) -> (&str, &str) {
    let named = line
        .find(|letter: char| !letter.is_ascii_alphabetic())
        .unwrap_or(line.len());
    line.split_at(named)
}

impl Modes {
    /// Opens the command line, over the finder's list where what's
    /// typed there is given.
    pub(super) fn commands(&mut self, over: Option<String>) {
        self.over = over;
        self.completing = None;
        self.caret.ends();
        self.mode = Mode::Command(String::new());
    }

    /// Which way a key goes through the menu, where it's one of the
    /// menu's. Tab goes to the next and Shift+Tab to the one before,
    /// wherever the line stands. Ctrl+N and Ctrl+P go so wherever
    /// they don't recall a line he ran ([`Modes::recalls`]). Ctrl+Y,
    /// which takes the menu's chosen line, takes its first where
    /// none is chosen yet and something is typed. Up and Down are
    /// his editor's history alone, and no keys of the menu's.
    fn steps(&self, key: &KeyEvent) -> Option<bool> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        let written = self.completing.is_some();
        let typed = matches!(&self.mode, Mode::Command(typed) if !typed.is_empty());
        match key.code {
            // A terminal says Shift+Tab as a key of its own, or as
            // Tab with Shift held where it says what's held.
            KeyCode::BackTab => Some(true),
            KeyCode::Tab => Some(key.modifiers.contains(KeyModifiers::SHIFT)),
            KeyCode::Char('p') if control => Some(true),
            KeyCode::Char('n') if control => Some(false),
            KeyCode::Char('y') if control && typed && !written => Some(false),
            _ => None,
        }
    }

    /// Which way a key goes through the lines he ran before, and
    /// whether through every one of them, where it's a key that
    /// recalls one. Up goes to the one before that begins as the
    /// line does and Down to the one after, wherever the line
    /// stands, as in his editor. Ctrl+P and Ctrl+N go through every
    /// line, there while its menu shows none: here on a line with
    /// nothing typed, so `:` and Ctrl+P is his way to the command
    /// he ran last, and from one of them on until any other key;
    /// once something is typed or Tab has written they are the
    /// menu's.
    fn recalls(&self, key: &KeyEvent) -> Option<(bool, bool)> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        let typed = matches!(&self.mode, Mode::Command(typed) if !typed.is_empty());
        // What Tab wrote is typed, and no line is gone through by
        // then, so the menu's keys are the menu's there too.
        let menu = typed && !self.history.recalling();
        match key.code {
            KeyCode::Up => Some((true, false)),
            KeyCode::Down => Some((false, false)),
            KeyCode::Char('p') if control && !menu => Some((true, true)),
            KeyCode::Char('n') if control && !menu => Some((false, true)),
            _ => None,
        }
    }

    /// Writes the line he ran before the one written, or after it,
    /// and the menu over the line as it now reads. What Tab wrote
    /// is the line as typed by then, as at any key but the menu's.
    /// The lines gone through begin as the line does up to the
    /// caret, as in his editor, where Down past the newest writes
    /// that much of it back.
    fn recalled(&mut self, back: bool, every: bool) -> Vec<Does> {
        self.completing = None;
        let Mode::Command(typed) = &mut self.mode else {
            return vec![];
        };
        let begins = typed[..self.caret.at(typed)].to_owned();
        if let Some(line) = self.history.recall(&begins, back, every) {
            *typed = line;
            // A line written whole has the caret at its end.
            self.caret.ends();
        }
        self.note = None;
        vec![]
    }

    /// Writes the next of what could finish the line, or the one
    /// before: a command's whole name while the name is being typed,
    /// after `:b` or `:bd` a buffer, after `:e` any cell, and after
    /// `:Sprout` the place it names first, which the window is asked
    /// for since it holds them. Any other line has nothing to finish
    /// it. What's finished is the word the
    /// caret stands after, as in his editor: what follows the caret
    /// stays as it was, and the caret is after the word written.
    pub(super) fn completes(&mut self, back: bool) -> Vec<Does> {
        let Mode::Command(typed) = &self.mode else {
            return vec![];
        };
        if let Some(chosen) = &mut self.completing {
            let many = chosen.offered.len();
            chosen.at = (chosen.at + if back { many - 1 } else { 1 }) % many;
            self.written();
            return vec![];
        }
        let (before, after) = typed.split_at(self.caret.at(typed));
        let line = before.trim_start();
        let (name, rest) = split(line);
        if rest.is_empty() {
            let lead = &before[..before.len() - line.len()];
            let over = self.over.is_some();
            let offered = could(name)
                .iter()
                .map(|known| Offer {
                    writes: format!("{lead}{}{after}", known.whole),
                    says: Vec::new(),
                    about: known.does(over),
                })
                .collect();
            let from = lead.len();
            self.offer(from, offered, back);
            return vec![];
        }
        if let Some(typed) = self.place_typed() {
            return vec![Does::Places { typed, back }];
        }
        let Some((said, every)) = self.names_a_cell() else {
            return vec![];
        };
        vec![Does::Complete { said, back, every }]
    }

    /// The name being typed after a command that takes a cell, and
    /// whether it takes every cell (`:e`) or a buffer alone (`:b`
    /// and `:bd`): what the window is asked with for those that
    /// could finish it. The name is what's typed of it up to the
    /// caret.
    fn names_a_cell(&self) -> Option<(String, bool)> {
        let Mode::Command(typed) = &self.mode else {
            return None;
        };
        let before = &typed[..self.caret.at(typed)];
        let (name, rest) = split(before.trim_start());
        let named = COMMANDS.iter().find(|known| known.named_by(name));
        let every = match named.map(|known| known.runs) {
            Some(Runs::Edits) => true,
            Some(Runs::Opens | Runs::Unlists) => false,
            _ => return None,
        };
        rest.starts_with(' ')
            .then(|| (rest.trim().to_owned(), every))
    }

    /// Asks the window to list what could finish the name the line
    /// now ends on, where it's a cell's: his editor's line lists
    /// what fits an argument as it's typed, as it lists commands.
    /// Not while the caret stands before the line's end, where what
    /// he types is no longer the end of a name.
    fn fits(&self) -> Vec<Does> {
        let asks = |(said, every)| Does::Lists { said, every };
        let ends = self.caret.behind() == 0;
        // The place a `:Sprout` line names is listed as it's typed
        // too, once something of it is (placed.rs).
        let place = self.place_typed().filter(|typed| ends && !typed.is_empty());
        if let Some(typed) = place {
            return vec![Does::Fit { typed }];
        }
        let named = self.names_a_cell().filter(|_| ends);
        named.map(asks).into_iter().collect()
    }

    /// Takes what could finish the line and writes the first of it,
    /// or the last where he went back from the line as typed. The
    /// word each finishes begins `from` letters into what it writes.
    pub(super) fn offer(&mut self, from: usize, offered: Vec<Offer>, back: bool) {
        let Mode::Command(typed) = &self.mode else {
            return;
        };
        if offered.is_empty() {
            return;
        }
        let at = if back { offered.len() - 1 } else { 0 };
        self.completing = Some(Completing {
            typed: typed.clone(),
            from,
            tail: typed.len() - self.caret.at(typed),
            offered,
            at,
        });
        self.written();
    }

    fn written(&mut self) {
        if let Some(Completing { offered, at, .. }) = &self.completing {
            let Offer { writes, says, .. } = &offered[*at];
            self.mode = Mode::Command(writes.clone());
            self.note = (!says.is_empty()).then(|| says.clone());
        }
    }

    /// Takes the cells that could finish the name being typed after
    /// a command, each
    /// by its address and its name, and writes the first: the address
    /// on the line, since only that names one cell for certain, and
    /// the name at the line's right with which of them it is.
    pub fn offered(&mut self, cells: Vec<(String, String)>, back: bool) {
        let Mode::Command(typed) = &self.mode else {
            return;
        };
        let (before, after) = typed.split_at(self.caret.at(typed));
        let (name, _) = split(before.trim_start());
        let many = cells.len();
        let offered = cells
            .into_iter()
            .enumerate()
            .map(|(nth, (address, called))| {
                let which = format!("{} of {many}", nth + 1);
                Offer {
                    writes: format!("{name} {address}{after}"),
                    says: vec![called.clone(), which],
                    about: called,
                }
            })
            .collect();
        self.offer(name.len() + 1, offered, back);
    }

    /// Takes a paste as typed: the menu is over the line as it now
    /// reads, and nothing is gone through any more.
    pub(super) fn pasted(&mut self) -> Vec<Does> {
        self.completing = None;
        self.history.ends();
        if self.places() {
            // A place pasted is no command the menu could finish.
            self.note = self.asking();
        } else if matches!(self.mode, Mode::Command(_)) {
            self.note = None;
            return self.fits();
        }
        vec![]
    }

    pub(super) fn command(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        if self.places() {
            return self.names_a_place(key, now);
        }
        if let Some((back, every)) = self.recalls(key) {
            return self.recalled(back, every);
        }
        self.history.ends();
        if let Some(back) = self.steps(key) {
            return self.completes(back);
        }
        // Any other key ends the going through: what's written is the
        // line now, as if he had typed it.
        let chosen = self.completing.take();
        let Mode::Command(typed) = &mut self.mode else {
            return vec![];
        };
        match (key.code, chosen) {
            // A line left is kept as one run is, as his editor keeps it.
            (code, _) if code == KeyCode::Esc || (control && code == KeyCode::Char('c')) => {
                self.history.ran(typed);
                self.mode = self.ended();
            }
            // Ctrl+E puts the menu away: the line is as he typed it.
            // With none written it goes to the line's end.
            (KeyCode::Char('e'), Some(chosen)) if control => *typed = chosen.typed,
            // A key that erases gives normal on an empty line, as
            // Vim's does.
            _ if caret::leaves(key) && typed.is_empty() => self.mode = self.ended(),
            (KeyCode::Enter, _) => {
                let line = std::mem::take(typed);
                self.history.ran(&line);
                return self.commanded(line.trim(), now);
            }
            // Any other key of the line's moves the caret in it or
            // edits it there (caret.rs).
            _ => {
                self.caret.edits(typed, key);
            }
        }
        // Nothing is said of the line while it's typed: what was
        // said before the key is of the line as it was.
        self.note = None;
        self.fits()
    }

    /// What `:Sprout` does with what follows it: the work is started,
    /// or, with a `!` and no place named, he is asked where it begins
    /// before the node is (placing.rs), which only the window's keys
    /// at rest can be. With no work said it starts none, and says
    /// what it takes.
    fn sprouts(&mut self, asks: bool, after: &str) -> Vec<Does> {
        let Some(asked) = sprout(after) else {
            // Vim's own words for it, letter for letter.
            let takes = ":Sprout [//zone or ~/folder] WORDS";
            self.note = Some(parts(&["E471: Argument required", takes]));
            return vec![];
        };
        match &asked {
            Does::Sprout { words, place: None } if asks && self.asks_where(words) => vec![],
            _ => vec![asked],
        }
    }

    /// Runs a command a count came before, as his editor does, or
    /// gives none where the count changes nothing and the command
    /// runs as it would alone. `:3b` opens the buffer of that number,
    /// as `:b 3` does, and `:3bd` takes it off the list. `:3bn` and
    /// `:3bp` go that many buffers round, and `:3bf` and `:3bl` go
    /// where they go with none. `:3messages` runs as it would alone
    /// and reads its count where it runs. The count before `:q` is
    /// a window's, and this window is the first and the only one, so
    /// nought and one close it and any other is out of range. A
    /// command that takes no count says so in that editor's words,
    /// and one it gives a count some other meaning is no command
    /// here yet.
    fn ranged(&mut self, runs: Runs, count: u32, line: &str, after: &str) -> Option<Vec<Does>> {
        let bare = after.is_empty();
        let said = match runs {
            Runs::Opens if bare => return Some(vec![Does::Numbered(count, Counted::Line)]),
            Runs::Unlists if bare => return Some(vec![Does::Numbered(count, Counted::Unlists)]),
            Runs::Steps { back } => return Some(self.rounds(back, Some(count), after)),
            Runs::Ends { .. } | Runs::Messages => return None,
            Runs::Closes if count < 2 => return None,
            Runs::Closes => "E16: Invalid range".to_owned(),
            Runs::Opens | Runs::Unlists => {
                format!("E492: Not an editor command: {line}")
            }
            _ => "E481: No range allowed".to_owned(),
        };
        self.note = Some(parts(&[&said]));
        Some(vec![])
    }

    /// Goes as many buffers round as `:bn` or `:bp` was told: the
    /// number after it, which his editor takes over a count before
    /// it, or else that count, nought of which is one, or else one.
    /// Nought after it, and anything after it but a number, are
    /// said in that editor's words.
    fn rounds(&mut self, back: bool, count: Option<u32>, after: &str) -> Vec<Does> {
        let rest = after.trim_start_matches(|figure: char| figure.is_ascii_digit());
        let figures = &after[..after.len() - rest.len()];
        let times = match figures {
            "" => count.unwrap_or(1).max(1),
            figures => figures.parse().unwrap_or(u32::MAX),
        };
        let said = match times {
            _ if !rest.is_empty() => format!("E488: Trailing characters: {}", rest.trim_start()),
            0 => "E939: Positive count required".to_owned(),
            times => return vec![Does::Along { back, times }],
        };
        self.note = Some(parts(&[&said]));
        vec![]
    }

    /// Runs the line at Return. Over the finder's list the command
    /// that closes takes the finder away and leaves the window, as
    /// `:q` in his editor closes the float his cursor is in; any
    /// other leaves him in the list, one that goes to a cell too,
    /// until the window opens that cell and so takes the finder
    /// away, since where it opens none his editor's list stays.
    fn commanded(&mut self, line: &str, now: Instant) -> Vec<Does> {
        let count = counted(line);
        let (name, rest) = split(count.map_or(line, |(_, named)| named));
        // A `!` after the name forces nothing here, where nothing is
        // lost by any command, and is taken as Vim takes it.
        let after = rest.strip_prefix('!').unwrap_or(rest).trim();
        let runs = COMMANDS
            .iter()
            .find(|known| known.named_by(name))
            .map(|known| known.runs);
        let under = self.over.take();
        let over = under.is_some();
        self.mode = under.map_or(Mode::Normal, Mode::Listed);
        self.note = None;
        // Held, it would wipe what's said next and give the cell the
        // keys, or open the cell chosen in the list.
        self.asked = Some((KeyCode::Enter, now, Pressed::Once));
        if let Some(goes) = lined(line, over) {
            return vec![goes];
        }
        let counted = runs.zip(count);
        if let Some(does) =
            counted.and_then(|(runs, (count, _))| self.ranged(runs, count, line, after))
        {
            return does;
        }
        match runs {
            _ if line.is_empty() => vec![],
            None => {
                // Vim's own words for it, letter for letter, and
                // nothing after them: what he reads in his editor
                // for the same slip.
                let unknown = format!("E492: Not an editor command: {line}");
                self.note = Some(parts(&[&unknown]));
                vec![]
            }
            // As `:b` alone stays on the buffer he's in, and `:e`
            // alone reads again a file that here is as it is.
            Some(Runs::Opens | Runs::Edits) if after.is_empty() => vec![],
            // `:e .` lists the folder he's in, as `:Explore` does.
            Some(Runs::Edits) if after == "." => self.floated(Does::Browse),
            // A buffer's number begins at one, so nought names none:
            // Vim's own words for it, of `:b` and of `:bd` alike.
            Some(Runs::Opens | Runs::Unlists) if numbered(after) == Some(0) => {
                self.note = Some(parts(&["E939: Positive count required"]));
                vec![]
            }
            Some(open @ (Runs::Opens | Runs::Edits)) => {
                vec![match after {
                    // `#` is the buffer he was in before this one, and
                    // with none his editor says of each what is its own.
                    "#" if open == Runs::Edits => Does::Alternate,
                    "#" => Does::Back,
                    _ if open == Runs::Edits => Does::Edit(after.to_owned()),
                    _ => Does::Named(after.to_owned()),
                }]
            }
            // Over a list it leaves him in the list, as `:bd` over
            // `:ls` leaves the list on his screen.
            Some(Runs::Unlists) => vec![Does::Delete(after.to_owned())],
            // What follows it is typed over the list, so `:h close`
            // lists the keys that close; over a list too, which the
            // keys' own takes the place of.
            Some(Runs::Helps) => {
                self.mode = Mode::Listed(after.to_owned());
                vec![Does::Keys]
            }
            Some(Runs::Sprouts) => self.sprouts(rest.starts_with('!'), after),
            // A command of the window's own that loses nothing takes
            // no `!`, as one his editor is given with no `-bang`
            // takes none. Vim's own words for it.
            Some(Runs::Records | Runs::Messages) if rest.starts_with('!') => {
                self.note = Some(parts(&["E477: No ! allowed"]));
                vec![]
            }
            // Over a list it takes the finder away, since the page
            // takes the place of the cell shown under it; told to
            // forget them it shows nothing, and the list stays. A
            // count before it is the newest so many, nought of them
            // one, as his editor counts them.
            Some(Runs::Messages) if after.is_empty() || after == "clear" => {
                let clear = after == "clear";
                let newest = count.map(|(newest, _)| newest.max(1));
                if !clear {
                    self.mode = Mode::Normal;
                }
                vec![Does::Messages { clear, newest }]
            }
            Some(Runs::Messages) => {
                // Vim's own words for it, and nothing after them.
                self.note = Some(parts(&["E474: Invalid argument"]));
                vec![]
            }
            // A number after it names a buffer, as `:b` takes one:
            // the record is of that buffer's session, cell or none.
            Some(Runs::Records) if numbered(after).is_some() => {
                self.mode = Mode::Normal;
                vec![Does::Record(numbered(after))]
            }
            Some(Runs::Steps { back }) => self.rounds(back, None, after),
            Some(_) if !after.is_empty() => {
                // Vim's own words for it.
                self.note = Some(vec![format!("E488: Trailing characters: {after}")]);
                vec![]
            }
            Some(Runs::Closes) => {
                self.mode = Mode::Normal;
                if over { vec![] } else { vec![Does::Leave] }
            }
            // Over a list it takes the finder away, since the record
            // is of the cell shown under it and takes that one's place.
            Some(Runs::Records) => {
                self.mode = Mode::Normal;
                vec![Does::Record(None)]
            }
            Some(Runs::Unlights) => vec![Does::Seek(Seek::Unlights)],
            // Over a list too, which goes with the window.
            Some(Runs::Restarts) => vec![Does::Restart],
            // Over a list too, which the one named takes the place
            // of, as the keys' own does.
            Some(Runs::Lists) => self.floated(Does::Buffers),
            Some(Runs::Browses) => self.floated(Does::Browse),
            Some(Runs::Looks) => self.floated(Does::Looks),
            Some(Runs::Ends { last }) => vec![Does::Edge { last }],
        }
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted};
    use super::*;
    use crate::pressed::{CONTROL, NONE, SHIFT, key, pressed};

    /// The command line with something typed on it.
    fn typed_on(line: &str) -> Modes {
        let mut modes = normal();
        let keys: Vec<_> = format!(":{line}").chars().map(letter).collect();
        pressed(&mut modes, &keys);
        assert_eq!(modes.mode, Mode::Command(line.to_owned()));
        modes
    }

    /// What's on the command line.
    fn line(modes: &Modes) -> &str {
        match &modes.mode {
            Mode::Command(typed) => typed,
            other => panic!("the keys are {other:?}'s, not the command line's"),
        }
    }

    /// Two cells the window could offer the line, by address and name.
    fn two_cells() -> Vec<(String, String)> {
        let cell = |address: &str, name: &str| (address.to_owned(), name.to_owned());
        vec![cell("GATE01", "Gate on a Room"), cell("GATE02", "Gate Two")]
    }

    /// Types a line on the command line and runs it: what that did,
    /// apart from the lists a cell's name, or a place's, asks for
    /// as it's typed.
    fn ran(modes: &mut Modes, line: &str) -> Vec<Does> {
        let keys: Vec<_> = format!(":{line}")
            .chars()
            .map(letter)
            .chain([key(KeyCode::Enter, NONE)])
            .collect();
        let mut did = pressed(modes, &keys);
        did.retain(|does| !matches!(does, Does::Lists { .. } | Does::Fit { .. }));
        did
    }

    /// The finder's list, the keys its own.
    fn listing() -> Modes {
        let mut modes = normal();
        pressed(
            &mut modes,
            &[letter(' '), letter('f'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(modes.mode, Mode::Listed(String::new()));
        modes
    }

    #[test]
    fn a_command_is_named_by_anything_from_its_short_form_to_its_whole_name() {
        for known in &COMMANDS {
            for letters in 1..=known.whole.len() {
                let name = &known.whole[..letters];
                let named: Vec<&str> = COMMANDS
                    .iter()
                    .filter(|known| known.named_by(name))
                    .map(|known| known.whole)
                    .collect();
                if letters < known.short.len() {
                    assert!(
                        !named.contains(&known.whole),
                        "{name} is short of {}, and names {}",
                        known.short,
                        known.whole
                    );
                } else {
                    assert_eq!(named, [known.whole], "what {name} names");
                }
            }
        }
    }

    #[test]
    fn vim_s_short_forms_run_what_the_whole_names_do() {
        let both = |short: &str, whole: &str, does: &[Does]| {
            for line in [short, whole] {
                assert_eq!(ran(&mut normal(), line), does, "what :{line} does");
            }
        };
        both("q", "quit", &[Does::Leave]);
        // Vim's `:res` is `:resize`, which the portal has none of.
        both("rest", "restart", &[Does::Restart]);
        assert_eq!(ran(&mut normal(), "res"), [], "what :res does");
        both("noh", "nohlsearch", &[Does::Seek(Seek::Unlights)]);
        let (on, back) = (false, true);
        both("bn", "bnext", &[Does::Along { back: on, times: 1 }]);
        both("bp", "bprevious", &[Does::Along { back, times: 1 }]);
        both("bN", "bNext", &[Does::Along { back, times: 1 }]);
        both("ls", "buffers", &[Does::Buffers]);
        both("ls", "files", &[Does::Buffers]);
        both("b gate", "buffer gate", &[Does::Named("gate".to_owned())]);
        both("bf", "bfirst", &[Does::Edge { last: false }]);
        both("br", "brewind", &[Does::Edge { last: false }]);
        both("bl", "blast", &[Does::Edge { last: true }]);
        both("bd", "bdelete", &[Does::Delete(String::new())]);
        both("bd 3", "bdelete 3", &[Does::Delete("3".to_owned())]);
        both("e gate", "edit gate", &[Does::Edit("gate".to_owned())]);
        both("Ex", "Explore", &[Does::Browse]);
        // A letter more than a name, or fewer than its short form, is
        // no command, as in Vim.
        for line in [
            "qx", "no", "l", "bnx", "LS", "E", "ex", "bdx", "edits", "L", "looks",
        ] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(
                noted(&modes),
                [unknown.as_str()],
                "his editor's words alone"
            );
        }
    }

    #[test]
    fn sprout_takes_the_work_whole_and_a_place_named_before_it() {
        let sprouts = |words: &str, place: Option<&str>| {
            vec![Does::Sprout {
                words: words.to_owned(),
                place: place.map(str::to_owned),
            }]
        };
        // A command of his own is named by a capital, as in Vim, and
        // this one by its whole word in small letters too.
        for name in ["Sp", "Spr", "Sprout", "sprout"] {
            let line = format!("{name}  mend the gate's hinge ");
            let does = ran(&mut normal(), &line);
            assert_eq!(does, sprouts("mend the gate's hinge", None), ":{line}");
        }
        // A `!` has him asked where it begins before the node is,
        // where no place is named and the keys are the window's.
        let mut modes = normal();
        assert_eq!(ran(&mut modes, "Sprout! mend it"), [], "started unasked");
        assert!(modes.places(), "a ! asked for no place");
        assert_eq!(noted(&modes)[1], "for: mend it");
        let placed = "Sp! //system/reef mend it";
        let within = sprouts("//system/reef mend it", Some("//system/reef"));
        assert_eq!(ran(&mut normal(), placed), within, "asked for one named");
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "Sp! mend it"), sprouts("mend it", None));
        assert!(!modes.places(), "asked over a list");
        // What follows is the work whole, whatever it holds.
        let pull = "https://github.com/Jitsusama/core.nix/pull/9488";
        let asked = format!("Sprout {pull}");
        assert_eq!(ran(&mut normal(), &asked), sprouts(pull, None));
        let dashed = "Sprout --join it ++in=x # | !";
        let whole = sprouts("--join it ++in=x # | !", None);
        assert_eq!(ran(&mut normal(), dashed), whole);
        let placed = "Sprout ++in=//system/reef  mend it";
        let within = sprouts("mend it", Some("//system/reef"));
        assert_eq!(ran(&mut normal(), placed), within);
        // A zone said first is where the work begins, and the words
        // are the work whole, the zone among them.
        let zoned = "//system/reef review the hinge";
        let within = sprouts(zoned, Some("//system/reef"));
        assert_eq!(ran(&mut normal(), &format!("Sprout {zoned}")), within);
        let alone = sprouts("//system/reef", Some("//system/reef"));
        assert_eq!(ran(&mut normal(), "Sprout //system/reef"), alone);
        // A folder of his home said first is where it begins too,
        // with nothing before it to remember, and no `!` asks for
        // a place he named so.
        let homed = "~/src/kelp review the hinge";
        let within = sprouts(homed, Some("~/src/kelp"));
        assert_eq!(ran(&mut normal(), &format!("Sprout {homed}")), within);
        assert_eq!(ran(&mut normal(), &format!("Sp! {homed}")), within);
        let alone = sprouts("~/src/kelp", Some("~/src/kelp"));
        assert_eq!(ran(&mut normal(), "Sprout ~/src/kelp"), alone);
        // Two slashes before nothing, before a third or before what
        // no path holds name no zone, and neither does one said
        // after the first word. His home alone names no folder of
        // it, another's home is none of his, and a slash alone
        // may open a word of the work.
        for unzoned in [
            "// mend it",
            "///reef mend it",
            "//reef?x=1 mend it",
            "mend //system/reef",
            "~ mend it",
            "~/ mend it",
            "~tern/src mend it",
            "/src/kelp mend it",
            "mend ~/src/kelp",
        ] {
            let asked = format!("Sprout {unzoned}");
            assert_eq!(
                ran(&mut normal(), &asked),
                sprouts(unzoned, None),
                ":{asked}"
            );
        }
        // Over the finder's list it leaves him in the list.
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "Sp mend it"), sprouts("mend it", None));
        assert_eq!(modes.mode, Mode::Listed(String::new()));
        // With no work said it starts none, and says what it takes.
        for line in ["Sprout", "sprout  ", "Sp ++in=reef", "Sp ++in= mend it"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let takes = ":Sprout [//zone or ~/folder] WORDS";
            assert_eq!(noted(&modes), ["E471: Argument required", takes], ":{line}");
        }
        // Small letters short of the whole word are no command, and
        // Vim's own `:sp` is none here.
        for line in ["sp", "sprou x", "S x", "sprouts x"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
        let mut modes = normal();
        pressed(&mut modes, &[letter(':'), letter('s')]);
        let menu = modes.suggested().expect("a menu over the line");
        assert_eq!(menu.rows[0].word, "sprout", "what :s could be");
    }

    #[test]
    fn record_asks_for_the_record_of_the_session_shown_or_of_a_buffer_by_its_number() {
        for line in ["Rec", "Reco", "Record"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [Does::Record(None)], ":{line}");
            assert_eq!(modes.mode, Mode::Normal, ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Over the finder's list it takes the finder away: the
        // record is of the cell shown under it.
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "Rec"), [Does::Record(None)]);
        assert_eq!(modes.mode, Mode::Normal);
        // A number after it is a buffer's, as `:b` takes one, and
        // the record is of that buffer's session.
        for (line, number) in [("Record 3", 3), ("Rec 12", 12), ("Record  0", 0)] {
            let mut modes = listing();
            assert_eq!(ran(&mut modes, line), [Does::Record(Some(number))]);
            assert_eq!(modes.mode, Mode::Normal, ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Nothing is forced by it, so it takes no `!`, with words
        // after it or none.
        for line in ["Record!", "Rec!", "Record! GATE01", "Record! 3"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            assert_eq!(noted(&modes), ["E477: No ! allowed"], "what :{line} says");
        }
        // A buffer is named by its number alone, so words after it
        // that are none are refused, as are words after a number.
        for after in ["GATE01", "3 4", "-3", "+3", "3rd", "99999999999"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, &format!("Record {after}")), []);
            let trailing = format!("E488: Trailing characters: {after}");
            assert_eq!(noted(&modes), [trailing.as_str()]);
        }
        // Short of its short form, or in small letters, it's none.
        for line in ["R", "Re", "rec", "record", "Records"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
    }

    #[test]
    fn messages_asks_for_what_the_line_told_him_or_to_forget_it_as_his_editor_s_does() {
        let (newest, clear) = (None, false);
        let shows = [Does::Messages { clear, newest }];
        for line in ["mes", "mess", "messages"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), shows, ":{line}");
            assert_eq!(modes.mode, Mode::Normal, ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Over the finder's list it takes the finder away: the
        // page takes the place of the cell shown under it.
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "mes"), shows);
        assert_eq!(modes.mode, Mode::Normal);
        // Told to forget them it shows nothing, and says nothing.
        for line in ["messages clear", "mes clear", "messages  clear"] {
            let mut modes = normal();
            let forgets = [Does::Messages {
                clear: true,
                newest,
            }];
            assert_eq!(ran(&mut modes, line), forgets, "what :{line} does");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Over the list, told to forget them leaves him in the list.
        let mut modes = listing();
        ran(&mut modes, "mes clear");
        assert_eq!(modes.mode, Mode::Listed(String::new()), ":mes clear");
        // A count before it is the newest so many, to show or to
        // keep, and nought of them is one, as Neovim 0.12.6 took
        // each of these.
        let counted = [
            ("2mes", false, 2),
            ("2messages", false, 2),
            ("2 mes", false, 2),
            ("0mes", false, 1),
            ("1mes", false, 1),
            ("99999999999mes", false, u32::MAX),
            ("2mes clear", true, 2),
            ("0mes clear", true, 1),
        ];
        for (line, clear, newest) in counted {
            let mut modes = normal();
            let newest = Some(newest);
            let does = [Does::Messages { clear, newest }];
            assert_eq!(ran(&mut modes, line), does, "what :{line} does");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Any other word after it is refused, and so is a `!`, in
        // his editor's words for each.
        for line in ["messages now", "mes 3", "messages clear all", "2mes x"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            assert_eq!(noted(&modes), ["E474: Invalid argument"], ":{line}");
        }
        for line in ["messages!", "mes! clear", "2mes!"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            assert_eq!(noted(&modes), ["E477: No ! allowed"], "what :{line} says");
        }
        // Short of its short form it's none: `:me` is his editor's
        // menus, which the portal has none of.
        for line in ["m", "me", "Messages"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
    }

    #[test]
    fn ls_gives_the_keys_to_the_list_of_buffers_and_explore_to_the_list_of_every_cell() {
        for (line, floats) in [
            ("ls", Does::Buffers),
            ("Ex", Does::Browse),
            ("e .", Does::Browse),
            ("Looks", Does::Looks),
            ("Lo", Does::Looks),
            ("Look", Does::Looks),
        ] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), from_ref(&floats), ":{line}");
            assert_eq!(modes.mode, Mode::Listed(String::new()), ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
            // Over a list the one named takes its place, with nothing
            // typed over it: what he typed was typed over the other.
            let mut modes = normal();
            pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
            pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
            assert_eq!(ran(&mut modes, line), [floats], ":{line} over a list");
            assert_eq!(modes.mode, Mode::Listed(String::new()), ":{line}");
        }
    }

    /// Neovim's own word on a line that names a line and nothing
    /// else: a line is the keys typed, the keys of Normal that
    /// leave its cursor on the same line and column from the same
    /// place, and `same`, read from Neovim 0.12.6 with no
    /// configuration over thirty lines, one of them shorter, from
    /// the tenth.
    const LINED: &str = include_str!("lined.neovim.txt");

    #[test]
    fn a_line_that_names_a_line_goes_to_it_as_the_keys_of_normal_that_go_there_do() {
        for said in LINED.lines() {
            let mut parts = said.split('\t');
            let (typed, keys) = (parts.next(), parts.next());
            assert_eq!(parts.next(), Some("same"), "{said}");
            let line = typed.and_then(|typed| typed.strip_prefix(':')?.strip_suffix("<CR>"));
            let line = line.expect("a line and Return").replace("<Space>", " ");
            let keys = keys.expect("keys").chars().filter(|key| *key != ' ');
            let keys: Vec<_> = keys.map(letter).collect();
            let by_keys = pressed(&mut normal(), &keys);
            assert_eq!(by_keys.len(), 1, "what {said} does by its keys");
            assert_eq!(ran(&mut normal(), &line), by_keys, "what :{line} does");
            // Over a list it is the row of that number, as it is by
            // those keys there, and the list stays.
            let mut modes = listing();
            let by_keys = pressed(&mut listing(), &keys);
            assert_eq!(
                ran(&mut modes, &line),
                by_keys,
                "what :{line} does over a list"
            );
            assert_eq!(modes.mode, Mode::Listed(String::new()), ":{line}");
        }
        assert_eq!(LINED.lines().count(), 27, "the lines read");
        // A number longer than any line's is the last, and a line
        // that is more than what names a line is no command still:
        // the higher of two first among them, and no lines on.
        let far = [Does::Go(Motion::Down, i32::MAX.unsigned_abs())];
        let long = "+99999999999";
        assert_eq!(ran(&mut normal(), long), far, "what :{long} does");
        let last = [Does::Scroll(Move::Line(u32::MAX))];
        assert_eq!(
            ran(&mut normal(), "99999999999"),
            last,
            "what :99999999999 does"
        );
        for line in [
            "7x", "+3x", "+-", "5,3", "3,", ",5", "3,5,7", "$,3", "+0", "-0",
        ] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
    }

    #[test]
    fn a_buffer_numbered_nought_is_said_to_be_none_and_a_cell_named_nought_is_edited() {
        for line in ["b 0", "b 00", "buffer 0", "bd 0", "bdelete 0"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let none = ["E939: Positive count required"];
            assert_eq!(noted(&modes), none, "what :{line} says");
        }
        // `:e` takes a name, which nought may be, and a number past
        // nought is the window's to look for.
        let mut modes = normal();
        let named = [Does::Edit("0".to_owned())];
        assert_eq!(ran(&mut modes, "e 0"), named, "what :e 0 does");
        let tenth = [Does::Named("10".to_owned())];
        assert_eq!(ran(&mut modes, "b 10"), tenth, "what :b 10 does");
    }

    #[test]
    fn e_goes_to_any_cell_named_after_it_and_bd_takes_a_buffer_off_the_list() {
        let mut modes = normal();
        let named = Does::Edit("the gate, on a room".to_owned());
        assert_eq!(ran(&mut modes, "e  the gate, on a room "), [named]);
        assert_eq!(modes.mode, Mode::Normal);
        // Vim's name for the file he was in before, and `!`, which
        // has nothing to force here.
        assert_eq!(ran(&mut modes, "e#"), [Does::Alternate]);
        assert_eq!(ran(&mut modes, "e #"), [Does::Alternate]);
        let forced = Does::Edit("GATE01".to_owned());
        assert_eq!(ran(&mut modes, "e! GATE01"), [forced]);
        // Alone it reads the file again there, and does nothing here.
        assert_eq!(ran(&mut modes, "e"), []);
        assert_eq!(modes.note, None, "what :e alone says");
        // `:bd` leaves him where he is: in the list where it was
        // typed over one, with what he had typed there.
        let unlists = Does::Delete("GATE01".to_owned());
        assert_eq!(ran(&mut modes, "bd GATE01"), from_ref(&unlists));
        assert_eq!(modes.mode, Mode::Normal);
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "bd! GATE01"), [unlists]);
        assert_eq!(modes.mode, Mode::Listed(String::new()));
    }

    #[test]
    fn b_goes_to_the_cell_named_after_it_and_to_the_one_before_by_its_sign() {
        let mut modes = normal();
        let named = Does::Named("the gate, on a room".to_owned());
        assert_eq!(ran(&mut modes, "b  the gate, on a room "), [named]);
        assert_eq!(modes.mode, Mode::Normal);
        // Vim's name for the buffer he was in before, with a space or
        // without one.
        assert_eq!(ran(&mut modes, "b#"), [Does::Back]);
        assert_eq!(ran(&mut modes, "b #"), [Does::Back]);
        assert_eq!(
            ran(&mut modes, "b! GATE01"),
            [Does::Named("GATE01".to_owned())]
        );
        // Alone it stays where he is, as Vim's does.
        assert_eq!(ran(&mut modes, "b"), []);
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(modes.note, None);
    }

    #[test]
    fn a_command_that_goes_to_a_cell_asks_for_it_and_leaves_the_list_to_the_window() {
        for (line, does) in [
            (
                "bn",
                Does::Along {
                    back: false,
                    times: 1,
                },
            ),
            (
                "bp",
                Does::Along {
                    back: true,
                    times: 1,
                },
            ),
            ("b gate", Does::Named("gate".to_owned())),
            ("b#", Does::Back),
            ("bf", Does::Edge { last: false }),
            ("bl", Does::Edge { last: true }),
            ("e gate", Does::Edit("gate".to_owned())),
        ] {
            let mut modes = listing();
            assert_eq!(ran(&mut modes, line), from_ref(&does), "what :{line} does");
            // The list stays until the window opens the cell, which
            // takes it away, since where none opens it stays.
            let listed = Mode::Listed(String::new());
            assert_eq!(modes.mode, listed, "where :{line} leaves him");
            assert_eq!(modes.under(), None);
            // Over no list it leaves him in Normal.
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [does], "what :{line} does");
            assert_eq!(modes.mode, Mode::Normal, "where :{line} leaves him");
        }
        // One that goes nowhere leaves him in the list.
        for line in ["b", "e", "noh", "nope", "q now", "bd"] {
            let mut modes = listing();
            ran(&mut modes, line);
            assert_eq!(
                modes.mode,
                Mode::Listed(String::new()),
                "where :{line} leaves him"
            );
        }
    }

    #[test]
    fn a_command_that_takes_nothing_says_what_followed_it_and_does_nothing() {
        for line in ["q now", "ls all", "bn x", "noh x", "q!!", "bf 2", "Ex all"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let (_, rest) = line.split_at(line.find([' ', '!']).expect("something follows"));
            let after = rest.strip_prefix('!').unwrap_or(rest).trim();
            assert_eq!(
                noted(&modes),
                [format!("E488: Trailing characters: {after}")]
            );
        }
        // Vim's `!` alone forces what needs no forcing.
        assert_eq!(ran(&mut normal(), "q!"), [Does::Leave]);
    }

    #[test]
    fn nothing_is_said_of_the_commands_at_the_line_s_right_while_one_is_typed() {
        // His editor's line lists none there, so neither does this
        // one: what could finish the line is in the menu over it
        // (suggests.rs), and the right says what Normal's says.
        for typed in ["", "qu", "qux", "b", "b ", "b g", "z "] {
            assert_eq!(typed_on(typed).note, None, "what :{typed} says");
        }
        // What was said before the line opened goes at the key that
        // opens it, as at any key of Normal's.
        let mut modes = normal();
        modes.note = Some(parts(&["sprouting"]));
        pressed(&mut modes, &[letter(':')]);
        assert_eq!(modes.note, None, "a note outlived the line's opening");
    }

    #[test]
    fn tab_writes_each_command_the_name_could_be_in_its_turn_and_goes_round() {
        let mut modes = typed_on("b");
        let tab = key(KeyCode::Tab, NONE);
        let round = ["buffer", "bnext", "bprevious", "bfirst", "blast", "bdelete"];
        for whole in round.into_iter().chain(["buffers", "buffer"]) {
            assert_eq!(pressed(&mut modes, from_ref(&tab)), []);
            assert_eq!(line(&modes), whole);
            // The line's right says nothing of the one written: the
            // menu over the line has it chosen.
            assert_eq!(modes.note, None, "what's said once {whole} is written");
        }
        // Over the finder's list the menu is the list's own.
        let mut modes = listing();
        pressed(&mut modes, &[letter(':'), letter('q'), tab]);
        assert_eq!(line(&modes), "quit");
        let menu = modes.suggested().expect("a menu over the line");
        assert_eq!(menu.rows[0].about, "closes the finder");
    }

    #[test]
    fn the_menu_s_keys_are_his_editor_s_each_way() {
        let next = key(KeyCode::Tab, NONE);
        // A terminal says Shift+Tab as a key of its own, or as Tab
        // with Shift held where it says what's held.
        for before in [key(KeyCode::BackTab, SHIFT), key(KeyCode::Tab, SHIFT)] {
            let mut modes = typed_on("");
            // Back from the line as typed is the menu's last.
            pressed(&mut modes, from_ref(&before));
            assert_eq!(line(&modes), "Looks", "{before:?} from nothing");
            pressed(&mut modes, from_ref(&before));
            assert_eq!(line(&modes), "Record", "{before:?} again");
            pressed(&mut modes, from_ref(&next));
            assert_eq!(line(&modes), "Looks", "Tab after");
            pressed(&mut modes, from_ref(&next));
            assert_eq!(line(&modes), "quit", "Tab past the last");
        }
        // Ctrl+N and Ctrl+P are the same two once something is typed.
        let (next, before) = (
            key(KeyCode::Char('n'), CONTROL),
            key(KeyCode::Char('p'), CONTROL),
        );
        let mut modes = typed_on("b");
        pressed(&mut modes, &[before.clone(), before]);
        assert_eq!(line(&modes), "bdelete");
        pressed(&mut modes, &[next.clone(), next]);
        assert_eq!(line(&modes), "buffer");
    }

    #[test]
    fn the_keys_that_recall_a_line_write_none_where_none_was_run() {
        // `:` and Up or Ctrl+P, then Return, runs his last command
        // again. Where he ran none the line writes none for him:
        // Return then runs nothing.
        let recalls = [
            key(KeyCode::Up, NONE),
            key(KeyCode::Down, NONE),
            key(KeyCode::Char('p'), CONTROL),
            key(KeyCode::Char('n'), CONTROL),
            key(KeyCode::Char('y'), CONTROL),
        ];
        for recall in &recalls {
            let mut modes = typed_on("");
            let said = modes.note.clone();
            assert_eq!(pressed(&mut modes, from_ref(recall)), []);
            assert_eq!(line(&modes), "", "the line after {recall:?}");
            assert_eq!(modes.note, said, "the menu after {recall:?}");
            let ran = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
            assert_eq!(ran, [], "what Return ran after {recall:?}");
            assert_eq!(modes.mode, Mode::Normal);
        }
        // The arrows are no keys of the menu's wherever the line
        // stands, and Ctrl+N is one once Tab has written.
        for arrow in &recalls[..2] {
            let mut modes = typed_on("b");
            pressed(&mut modes, from_ref(arrow));
            assert_eq!(line(&modes), "b", "the line after {arrow:?}");
        }
        let mut modes = typed_on("");
        pressed(&mut modes, &[key(KeyCode::Tab, NONE), recalls[3].clone()]);
        assert_eq!(line(&modes), "nohlsearch");
    }

    /// A window he ran three lines in, the last of them the newest.
    fn having_run() -> Modes {
        let mut modes = normal();
        ran(&mut modes, "b 2");
        ran(&mut modes, "Sprout mend the gate");
        assert_eq!(
            ran(&mut modes, " nosuch thing "),
            [],
            "a line that named none ran"
        );
        modes
    }

    #[test]
    fn up_and_ctrl_p_on_an_empty_line_write_the_lines_he_ran_from_the_last() {
        // One that named no command is kept too, as it's the one he
        // wants back to mend, without the blanks around it.
        for recall in [key(KeyCode::Up, NONE), key(KeyCode::Char('p'), CONTROL)] {
            let mut modes = having_run();
            pressed(&mut modes, &[letter(':'), recall.clone()]);
            assert_eq!(line(&modes), "nosuch thing", "after {recall:?}");
            // What was said of the line as it read goes with it.
            modes.note = Some(parts(&["E94: No matching buffer for thing"]));
            pressed(&mut modes, &[recall.clone(), recall.clone()]);
            assert_eq!(line(&modes), "b 2", "after {recall:?} thrice");
            // Nothing is said of the line recalled.
            assert_eq!(modes.note, None, "after {recall:?}");
            let ran = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
            assert_eq!(ran, [Does::Named("2".to_owned())], "after {recall:?}");
        }
        // Down and Ctrl+N go on to the newer, and past the newest to
        // the line as he typed it.
        for (older, newer) in [
            (key(KeyCode::Up, NONE), key(KeyCode::Down, NONE)),
            (
                key(KeyCode::Char('p'), CONTROL),
                key(KeyCode::Char('n'), CONTROL),
            ),
        ] {
            let mut modes = having_run();
            pressed(
                &mut modes,
                &[letter(':'), older.clone(), older, newer.clone()],
            );
            assert_eq!(line(&modes), "nosuch thing", "after {newer:?}");
            pressed(&mut modes, from_ref(&newer));
            assert_eq!(line(&modes), "", "after {newer:?} past the newest");
        }
    }

    #[test]
    fn up_and_down_keep_to_the_lines_that_begin_as_the_line_does() {
        let (up, down) = (key(KeyCode::Up, NONE), key(KeyCode::Down, NONE));
        let mut modes = having_run();
        ran(&mut modes, "b 3");
        pressed(&mut modes, &[letter(':'), letter('b'), up.clone()]);
        assert_eq!(line(&modes), "b 3");
        pressed(&mut modes, &[up.clone(), up.clone()]);
        assert_eq!(
            line(&modes),
            "b 2",
            "none older begins so, and the line is left be"
        );
        pressed(&mut modes, &[down.clone(), down]);
        assert_eq!(
            line(&modes),
            "b",
            "past the newest is the line as he typed it"
        );
        // With something typed and no line gone through, Ctrl+P and
        // Ctrl+N are the menu's, as before any line was kept.
        let mut modes = having_run();
        let before = key(KeyCode::Char('p'), CONTROL);
        pressed(&mut modes, &[letter(':'), letter('b'), before.clone()]);
        assert_eq!(line(&modes), "buffers");
        // And Up from what the menu wrote goes by that as typed:
        // Ctrl+P goes through the lines he ran from there on, and
        // Ctrl+E has nothing of the menu's to put back.
        let more = [letter(' '), letter('4'), key(KeyCode::Enter, NONE)];
        pressed(&mut modes, &more);
        pressed(&mut modes, &[letter(':'), letter('b'), before.clone(), up]);
        assert_eq!(line(&modes), "buffers 4");
        pressed(&mut modes, &[before.clone(), before]);
        assert_eq!(line(&modes), "Sprout mend the gate");
        pressed(&mut modes, &[key(KeyCode::Char('n'), CONTROL)]);
        assert_eq!(line(&modes), "nosuch thing");
        pressed(&mut modes, &[key(KeyCode::Char('e'), CONTROL)]);
        assert_eq!(line(&modes), "nosuch thing");
    }

    #[test]
    fn a_line_recalled_is_the_line_as_if_typed_once_any_other_key_comes() {
        let up = key(KeyCode::Up, NONE);
        let mut modes = having_run();
        ran(&mut modes, "b 3");
        pressed(
            &mut modes,
            &[letter(':'), up.clone(), key(KeyCode::Backspace, NONE)],
        );
        assert_eq!(line(&modes), "b ");
        // Up now goes by what the line reads, and not by the empty
        // line it was recalled over.
        pressed(&mut modes, &[up.clone(), up.clone()]);
        assert_eq!(line(&modes), "b 2");
        pressed(&mut modes, &[letter('5'), up.clone()]);
        assert_eq!(line(&modes), "b 25", "no line he ran begins so");
        // A paste is typed on it as a key is.
        let mut modes = having_run();
        pressed(&mut modes, &[letter(':'), up.clone()]);
        pressed(&mut modes, &[Event::Paste("s".to_owned()), up]);
        assert_eq!(line(&modes), "nosuch things");
    }

    #[test]
    fn the_line_s_keys_move_the_caret_through_it_and_what_s_typed_goes_in_there() {
        // A letter wrong at the start of a long line is mended there,
        // and nothing after it is typed again.
        let mut modes = typed_on("Xprout fix the gate");
        assert_eq!(modes.caret(), 19, "a line typed has the caret at its end");
        let mends = [
            key(KeyCode::Home, NONE),
            key(KeyCode::Delete, NONE),
            letter('S'),
        ];
        pressed(&mut modes, &mends);
        assert_eq!((line(&modes), modes.caret()), ("Sprout fix the gate", 1));
        // A paste goes in at the caret, as a letter does.
        let pasted = Event::Paste("++in=~/src".to_owned());
        pressed(
            &mut modes,
            &[key(KeyCode::Right, SHIFT), letter(' '), pasted],
        );
        assert_eq!(line(&modes), "Sprout ++in=~/src fix the gate");
        assert_eq!(modes.caret(), 17);
        // Return runs the whole line, wherever the caret stood in it.
        let ran = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        let words = "fix the gate".to_owned();
        let place = Some("~/src".to_owned());
        assert_eq!(ran, [Does::Sprout { words, place }]);
        assert_eq!(modes.caret(), 0, "no line is typed in Normal");
    }

    #[test]
    fn a_line_written_whole_has_the_caret_at_its_end_wherever_it_stood() {
        let (left, away) = (key(KeyCode::Left, NONE), key(KeyCode::Char('e'), CONTROL));
        let home = key(KeyCode::Home, NONE);
        // Ctrl+E, with no menu written, goes to the line's end as
        // his editor's does.
        let mut modes = typed_on("bu");
        pressed(&mut modes, &[left.clone(), away.clone()]);
        assert_eq!((line(&modes), modes.caret()), ("bu", 2));
        pressed(&mut modes, &[key(KeyCode::Char('b'), CONTROL)]);
        assert_eq!(modes.caret(), 0);
        // A key that erases does nothing at the start of a line with
        // something typed: only an empty line is left by it.
        let erases = [
            key(KeyCode::Backspace, NONE),
            key(KeyCode::Char('h'), CONTROL),
        ];
        pressed(&mut modes, &erases);
        assert_eq!((line(&modes), modes.caret()), ("bu", 0));
        pressed(&mut modes, from_ref(&away));
        assert_eq!((line(&modes), modes.caret()), ("bu", 2));
        // A line he ran before is written with the caret after it.
        let mut modes = having_run();
        pressed(
            &mut modes,
            &[letter(':'), letter('n'), letter('o'), left.clone()],
        );
        pressed(&mut modes, &[key(KeyCode::Up, NONE)]);
        assert_eq!((line(&modes), modes.caret()), ("nosuch thing", 12));
        // Down past the newest writes back what stood before the
        // caret, and no more of the line, as his editor does.
        pressed(&mut modes, &[key(KeyCode::Down, NONE)]);
        assert_eq!((line(&modes), modes.caret()), ("n", 1));
        // The lines gone through begin as the line does up to the
        // caret, whatever follows it; one with none is left be.
        let keys = [letter('b'), letter('z'), left.clone()];
        pressed(
            &mut modes,
            &[home.clone(), key(KeyCode::Esc, NONE), letter(':')],
        );
        pressed(&mut modes, &keys);
        pressed(&mut modes, &[key(KeyCode::Up, NONE)]);
        assert_eq!((line(&modes), modes.caret()), ("b 2", 3));
        pressed(
            &mut modes,
            &[key(KeyCode::Esc, NONE), letter(':'), letter('z')],
        );
        pressed(&mut modes, &[letter('b'), left, key(KeyCode::Up, NONE)]);
        assert_eq!((line(&modes), modes.caret()), ("zb", 1));
        // A line opened anew has it at its end too, whatever the
        // last one left.
        pressed(
            &mut modes,
            &[home, key(KeyCode::Esc, NONE), letter(':'), letter('q')],
        );
        assert_eq!((line(&modes), modes.caret()), ("q", 1));
    }

    // His editor, asked on 11 December 2026 (Neovim 0.12.6 with no
    // configuration): `:bu x`, Left twice and Tab write the first
    // command `bu` begins before ` x`, the caret after the command;
    // Tab again writes the next there; Ctrl+E puts `bu x` back, the
    // caret after `bu`; a letter after Ctrl+Y goes in at the caret;
    // `:  bu x` keeps its spaces; and `:buffer` with the caret after
    // `bu` has the command written before `ffer`.
    #[test]
    fn tab_finishes_the_word_the_caret_stands_after_and_what_follows_it_stays() {
        let (left, tab) = (key(KeyCode::Left, NONE), key(KeyCode::Tab, NONE));
        let twice = [left.clone(), left.clone()];
        let mut modes = typed_on("bu x");
        pressed(&mut modes, &twice);
        pressed(&mut modes, from_ref(&tab));
        assert_eq!((line(&modes), modes.caret()), ("buffer x", 6));
        // The menu lists each by the word it writes and by what he
        // typed of it, neither with what follows the caret.
        let listed = |modes: &Modes| {
            let menu = modes.suggested().expect("a menu over the line");
            let words: Vec<String> = menu.rows.into_iter().map(|row| row.word).collect();
            (words.join(" "), menu.sought, menu.from)
        };
        let both = ("buffer buffers".to_owned(), "bu".to_owned(), 0);
        assert_eq!(listed(&modes), both);
        pressed(&mut modes, from_ref(&tab));
        assert_eq!((line(&modes), modes.caret()), ("buffers x", 7));
        assert_eq!(listed(&modes), both);
        // Ctrl+E puts the line back as typed, the caret where it
        // was, and what Ctrl+Y keeps is typed on at the caret.
        pressed(&mut modes, &[key(KeyCode::Char('e'), CONTROL)]);
        assert_eq!((line(&modes), modes.caret()), ("bu x", 2));
        let keeps = [tab.clone(), key(KeyCode::Char('y'), CONTROL), letter('!')];
        pressed(&mut modes, &keeps);
        assert_eq!((line(&modes), modes.caret()), ("buffer! x", 7));
        // The spaces a line opens with stay, and a word is finished
        // inside a longer one as it is before a space.
        let mut modes = typed_on("  bu x");
        pressed(&mut modes, &twice);
        pressed(&mut modes, from_ref(&tab));
        assert_eq!((line(&modes), modes.caret()), ("  buffer x", 8));
        assert_eq!(listed(&modes).2, 2, "where the word begins");
        let mut modes = typed_on("buffer");
        pressed(&mut modes, &twice);
        pressed(&mut modes, &twice);
        pressed(&mut modes, from_ref(&tab));
        assert_eq!((line(&modes), modes.caret()), ("bufferffer", 6));
        // A cell's name is asked for by what's typed of it up to the
        // caret, and the address written stands before what follows.
        let mut modes = typed_on("b ga x");
        pressed(&mut modes, &twice);
        let (said, back, every) = ("ga".to_owned(), false, false);
        let asked = pressed(&mut modes, &[tab]);
        assert_eq!(asked, [Does::Complete { said, back, every }]);
        modes.offered(two_cells(), false);
        assert_eq!((line(&modes), modes.caret()), ("b GATE01 x", 8));
        let cells = ("GATE01 GATE02".to_owned(), "ga".to_owned(), 2);
        assert_eq!(listed(&modes), cells);
    }

    #[test]
    fn what_tab_wrote_is_the_line_as_if_typed_once_any_other_key_comes() {
        let tab = key(KeyCode::Tab, NONE);
        let mut modes = typed_on("q");
        pressed(&mut modes, from_ref(&tab));
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Enter, NONE)]),
            [Does::Leave]
        );
        let mut modes = typed_on("b");
        pressed(&mut modes, &[tab.clone(), letter(' '), letter('g')]);
        assert_eq!(line(&modes), "buffer g");
        assert_eq!(modes.note, None, "the line said what :buffer does");
        // Tab then begins anew from the line as it now reads.
        let mut modes = typed_on("b");
        pressed(&mut modes, &[tab.clone(), tab.clone(), letter('s')]);
        assert_eq!(line(&modes), "bnexts");
        pressed(&mut modes, &[key(KeyCode::Backspace, NONE), tab.clone()]);
        assert_eq!(line(&modes), "bnext");
        pressed(&mut modes, from_ref(&tab));
        assert_eq!(line(&modes), "bnext", "one name went round to another");
    }

    #[test]
    fn ctrl_y_keeps_what_the_menu_wrote_and_ctrl_e_puts_the_line_back() {
        let tab = key(KeyCode::Tab, NONE);
        let (takes, away) = (
            key(KeyCode::Char('y'), CONTROL),
            key(KeyCode::Char('e'), CONTROL),
        );
        let mut modes = typed_on("b");
        pressed(&mut modes, &[tab.clone(), tab.clone(), away.clone()]);
        assert_eq!(line(&modes), "b");
        assert_eq!(modes.note, None, "the line said what :b could be");
        // With nothing written it has nothing to put back, and what
        // was put back stays put.
        pressed(&mut modes, from_ref(&away));
        assert_eq!(line(&modes), "b");
        // Ctrl+Y where nothing is written yet takes the menu's first,
        // and then keeps it: the menu is over the name written.
        pressed(&mut modes, from_ref(&takes));
        assert_eq!(line(&modes), "buffer");
        pressed(&mut modes, from_ref(&takes));
        assert_eq!(line(&modes), "buffer");
        assert_eq!(modes.note, None, "the line said what the name could be");
        // Kept, it's what Ctrl+E has no older line to put back over.
        pressed(&mut modes, from_ref(&away));
        assert_eq!(line(&modes), "buffer");
    }

    #[test]
    fn tab_where_nothing_could_finish_the_line_leaves_it_be() {
        let tab = key(KeyCode::Tab, NONE);
        for typed in ["zz", "q now", "bn x", "b#", "b!x", "ls "] {
            let mut modes = typed_on(typed);
            let said = modes.note.clone();
            assert_eq!(pressed(&mut modes, from_ref(&tab)), [], "Tab on :{typed}");
            assert_eq!(line(&modes), typed);
            assert_eq!(modes.note, said, "what's said once Tab is on :{typed}");
        }
    }

    #[test]
    fn tab_after_b_asks_the_window_for_buffers_and_after_e_for_any_cell() {
        let tab = key(KeyCode::Tab, NONE);
        let among = |said: &str, back: bool, every: bool| {
            let said = said.to_owned();
            vec![Does::Complete { said, back, every }]
        };
        // `:bd` takes a buffer too, and `:e` any cell the node holds.
        for (command, every) in [
            ("bd", false),
            ("bdelete", false),
            ("e", true),
            ("edit", true),
        ] {
            let mut modes = typed_on(&format!("{command} ga"));
            let asked = pressed(&mut modes, from_ref(&tab));
            assert_eq!(asked, among("ga", false, every), "Tab after :{command}");
        }
        let asks = |said: &str, back: bool| among(said, back, false);
        let mut modes = typed_on("b ga");
        assert_eq!(pressed(&mut modes, from_ref(&tab)), asks("ga", false));
        assert_eq!(line(&modes), "b ga");
        let before = key(KeyCode::BackTab, SHIFT);
        assert_eq!(pressed(&mut modes, &[before]), asks("ga", true));
        // Whichever name he called the command by, and with nothing
        // said yet, which every cell could finish.
        let mut modes = typed_on("buffer ");
        assert_eq!(pressed(&mut modes, from_ref(&tab)), asks("", false));
        let mut modes = typed_on("b  the gate ");
        assert_eq!(pressed(&mut modes, &[tab]), asks("the gate", false));
    }

    #[test]
    fn the_cells_offered_are_written_by_address_and_said_by_name() {
        let tab = key(KeyCode::Tab, NONE);
        let mut modes = typed_on("buffer ga");
        modes.offered(two_cells(), false);
        assert_eq!(line(&modes), "buffer GATE01");
        assert_eq!(noted(&modes), ["Gate on a Room", "1 of 2"]);
        // The next is the next of those offered: the window isn't
        // asked again.
        assert_eq!(pressed(&mut modes, from_ref(&tab)), []);
        assert_eq!(line(&modes), "buffer GATE02");
        assert_eq!(noted(&modes), ["Gate Two", "2 of 2"]);
        pressed(&mut modes, from_ref(&tab));
        assert_eq!(line(&modes), "buffer GATE01");
        // Ctrl+E puts back what he typed, and Return opens the cell
        // written.
        pressed(&mut modes, &[key(KeyCode::Char('e'), CONTROL)]);
        assert_eq!(line(&modes), "buffer ga");
        assert_eq!(modes.note, None, "the name put away was said still");
        modes.offered(two_cells(), true);
        assert_eq!(line(&modes), "buffer GATE02");
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Enter, NONE)]),
            [Does::Named("GATE02".to_owned())]
        );
        // No cell offered leaves the line be, and so does an offer
        // that comes once the line is left.
        let mut modes = typed_on("b zz");
        modes.offered(Vec::new(), false);
        assert_eq!(line(&modes), "b zz");
        let mut modes = normal();
        modes.offered(two_cells(), false);
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(modes.note, None);
    }

    #[test]
    fn a_paste_onto_the_command_line_is_typed_there_as_far_as_its_first_line() {
        let mut modes = typed_on("b ");
        let pasted = Event::Paste("GATE01\nrm -rf".to_owned());
        // A cell's name pasted asks which fit it, as one typed does.
        let (said, every) = ("GATE01".to_owned(), false);
        assert_eq!(
            pressed(&mut modes, &[pasted]),
            [Does::Lists { said, every }]
        );
        assert_eq!(line(&modes), "b GATE01");
        // Nothing is said of what's pasted, as of what's typed.
        let mut modes = typed_on("");
        modes.note = Some(parts(&["E94: No matching buffer for thing"]));
        pressed(&mut modes, &[Event::Paste("qu".to_owned())]);
        assert_eq!(line(&modes), "qu");
        assert_eq!(modes.note, None, "the line said what :qu could be");
        // Pasted over a name Tab wrote, it goes after that name, which
        // Ctrl+E no longer takes away.
        let mut modes = typed_on("b");
        pressed(&mut modes, &[key(KeyCode::Tab, NONE)]);
        pressed(&mut modes, &[Event::Paste("s".to_owned())]);
        assert_eq!(line(&modes), "buffers");
        pressed(&mut modes, &[key(KeyCode::Char('e'), CONTROL)]);
        assert_eq!(line(&modes), "buffers");
    }

    #[test]
    fn the_command_line_is_left_by_escape_and_by_erasing_past_its_start() {
        let mut modes = normal();
        pressed(
            &mut modes,
            &[letter(':'), letter('q'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(modes.note, None);
        pressed(
            &mut modes,
            &[
                letter(':'),
                letter('q'),
                key(KeyCode::Backspace, NONE),
                key(KeyCode::Backspace, NONE),
            ],
        );
        assert_eq!(modes.mode, Mode::Normal);
    }

    /// Neovim's own word on what it says of a slip: each line the
    /// keys typed, a tab, and the message it then held, read from
    /// Neovim 0.12.6 with no configuration and the keys fed as typed.
    const REFUSALS: &str = include_str!("refusals.neovim.txt");

    #[test]
    fn a_slip_on_the_command_line_is_said_in_neovim_s_own_letters() {
        let mut read = 0;
        for said in REFUSALS.lines() {
            let (keys, message) = said.split_once('\t').expect("keys, a tab, a message");
            // What is said of a buffer, a mark or a search is the
            // window's to say (window.rs), with the cells it holds,
            // a buffer by a count before `:b` among them.
            let theirs = |line: &&str| {
                let named = line.trim_start_matches(|figure: char| figure.is_ascii_digit());
                !named.starts_with('b') && !named.starts_with("e#")
            };
            let line = keys.strip_prefix(':').filter(theirs);
            let Some(line) = line.and_then(|line| line.strip_suffix("<CR>")) else {
                continue;
            };
            let line = line.replace("<Space>", " ");
            let mut modes = normal();
            assert_eq!(ran(&mut modes, &line), [], "what :{line} does");
            assert_eq!(noted(&modes).first(), Some(&message), ":{line}");
            read += 1;
        }
        assert_eq!(read, 11, "the lines that are the command line's own");
    }

    #[test]
    fn a_count_before_bn_or_a_number_after_it_goes_that_many_buffers_round() {
        let goes = |line: &str, back: bool, times: u32| {
            let mut modes = normal();
            let along = [Does::Along { back, times }];
            assert_eq!(ran(&mut modes, line), along, "what :{line} does");
            assert_eq!(modes.note, None, "what :{line} says");
        };
        // A count before it, nought of which is one, as one is.
        let before = [
            ("2bn", 2),
            ("0bn", 1),
            ("1bn", 1),
            ("9bn", 9),
            ("2bn!", 2),
            ("2 bn", 2),
            ("2bnext", 2),
        ];
        for (line, times) in before {
            goes(line, false, times);
        }
        for (line, times) in [
            ("2bp", 2),
            ("0bp", 1),
            ("9bp", 9),
            ("2bN", 2),
            ("2bprevious", 2),
        ] {
            goes(line, true, times);
        }
        // A number after it, which is taken over a count before it.
        let after = [
            ("bn 2", 2),
            ("bn 7", 7),
            ("bnext 2", 2),
            ("bn2", 2),
            ("bn! 2", 2),
            ("2bn 3", 3),
            ("0bn 3", 3),
            ("2bn2", 2),
        ];
        for (line, times) in after {
            goes(line, false, times);
        }
        goes("bp 7", true, 7);
        goes("bN 2", true, 2);
        // Nought after it, and what is no number, in his editor's
        // words for each, which name what follows a number alone.
        let nought = "E939: Positive count required";
        let slips = [
            ("bn 0", nought),
            ("bp 0", nought),
            ("3bn 0", nought),
            ("bn x", "E488: Trailing characters: x"),
            ("2bn x", "E488: Trailing characters: x"),
            ("bn 2 3", "E488: Trailing characters: 3"),
            ("bn !", "E488: Trailing characters: !"),
        ];
        for (line, said) in slips {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            assert_eq!(noted(&modes), [said], "what :{line} says");
        }
    }

    #[test]
    fn a_count_before_bd_bf_bl_and_q_is_taken_as_his_editor_takes_each() {
        // The buffer of that number is the window's to take off the
        // list, or to say none has it, nought and one too long too.
        let third = [Does::Numbered(3, Counted::Unlists)];
        for line in ["3bd", "3bdelete", "3 bd", "3bd!"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), third, "what :{line} does");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        let none = [Does::Numbered(0, Counted::Unlists)];
        assert_eq!(ran(&mut normal(), "0bd"), none, "what :0bd does");
        let past = [Does::Numbered(u32::MAX, Counted::Unlists)];
        let long = "99999999999bd";
        assert_eq!(ran(&mut normal(), long), past, "what :{long} does");
        // The first and the last are the same whatever came before.
        let ends = [
            ("2bf", false),
            ("0bf", false),
            ("9bf", false),
            ("2br", false),
            ("2bl", true),
            ("0bl", true),
            ("9bl", true),
        ];
        for (line, last) in ends {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [Does::Edge { last }], ":{line}");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // The one window is the first: nought and one close it, as
        // `:q` alone does, and over a list they close the list.
        for line in ["1q", "0q", "1quit", "1q!", "1 q"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [Does::Leave], "what :{line} does");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "1q"), [], "what :1q does over a list");
        assert_eq!(modes.mode, Mode::Normal, ":1q over a list");
        // No window is the second, nor any past it.
        for line in ["2q", "9q", "99999999999q"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let said = ["E16: Invalid range"];
            assert_eq!(noted(&modes), said, "what :{line} says");
        }
    }

    #[test]
    fn a_count_before_b_opens_the_buffer_of_that_number_and_stays_no_command_before_others() {
        let second = [Does::Numbered(2, Counted::Line)];
        for line in ["2b", "2buffer", "2buf", "2 b", "02b", "2b!", "2b "] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), second, "what :{line} does");
            assert_eq!(modes.note, None, "what :{line} says");
        }
        // Nought and a count too long to hold are for the window to
        // say no buffer has, which none has.
        let none = [Does::Numbered(0, Counted::Line)];
        assert_eq!(ran(&mut normal(), "0b"), none, "what :0b does");
        let past = [Does::Numbered(u32::MAX, Counted::Line)];
        let long = "99999999999b";
        assert_eq!(ran(&mut normal(), long), past, "what :{long} does");
        // Over a list it leaves him in the list, as `:b 2` does.
        let mut modes = listing();
        assert_eq!(ran(&mut modes, "2b"), second, "what :2b does over a list");
        assert_eq!(modes.mode, Mode::Listed(String::new()), ":2b over a list");
        // A name after it, and a command his editor gives a count
        // another meaning, are no command here yet.
        for line in ["2b 3", "2bd 3", "2w"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("E492: Not an editor command: {line}");
            assert_eq!(noted(&modes), [unknown.as_str()], "what :{line} says");
        }
        // Each his editor gives no count to says so, by any of its
        // names, read from it as the table's three were.
        let none = [
            "noh",
            "ls",
            "e",
            "e!",
            "e GATE01",
            "Ex",
            "buffers",
            "files",
            "h",
            "rest",
            "Sp",
            "Sprout words",
            "Rec",
            "Lo",
        ];
        for named in none {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, &format!("2{named}")), [], ":2{named}");
            let said = ["E481: No range allowed"];
            assert_eq!(noted(&modes), said, "what :2{named} says");
        }
        assert_eq!(Counted::Line.none(9), "E16: Invalid range", "of :9b");
        assert_eq!(Counted::Unlists.none(9), "E16: Invalid range", "of :9bd");
        assert_eq!(
            Counted::Key.none(9),
            "E92: Buffer 9 not found",
            "of 9 Ctrl+^"
        );
    }

    #[test]
    fn a_command_nobody_knows_is_said_and_does_nothing() {
        let mut modes = normal();
        assert_eq!(ran(&mut modes, "w"), []);
        let unknown = "E492: Not an editor command: w";
        assert_eq!(noted(&modes), [unknown], "what :w says");
    }
}
