//! The window's side of the finder: what it holds while one floats, the
//! node asked for the cell its choice rests on, and the cell chosen
//! opened in the window's place.

use std::io::{self, Write};

use alacritty_terminal::grid::Scroll;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use crossterm::queue;
use crossterm::terminal::SetTitle;
use serde_json::Value;
use terminal_kit::layout::one_line;

use super::{Told, Window};
use crate::cell::Joined;
use crate::cells::{self, Cell};
use crate::finder::{self, Choice, Shows};
use crate::frame::{Caret, Frame};
use crate::modes::{Mode, Step};
use crate::reach::{Answered, Asked};

/// What a window holds while its finder floats.
#[derive(Debug, Default)]
pub(super) struct Finding {
    /// The cells that answer what's typed, and how many the node holds.
    found: Vec<Cell>,
    all: usize,
    choice: Choice,
    /// The address of the cell the node was last asked about.
    looked: Option<String>,
    /// That cell's session, once the node has said it.
    seen: Option<(String, Value)>,
}

impl<Out: Write> Window<Out> {
    /// What's typed in the finder, while one floats.
    fn sought(&self) -> Option<&str> {
        match &self.modes.mode {
            Mode::Find(typed) => Some(typed),
            _ => None,
        }
    }

    /// Finds again over what's typed and what the node now holds.
    fn find(&mut self) {
        let Some(typed) = self.sought() else {
            return;
        };
        let all = cells::sessions(&self.held);
        self.finding.found = finder::matching(&all, typed);
        self.finding.all = all.len();
    }

    /// Moves the finder's choice, over what's now typed. A window with
    /// no room to float one says so and stands on the cell instead.
    pub(super) fn choose(&mut self, step: Step) {
        if !self.floats() {
            return;
        }
        self.find();
        match step {
            Step::First => self.finding.choice.first(&self.finding.found),
            Step::By(rows) => self.finding.choice.by(rows, &self.finding.found),
        }
        self.look();
    }

    /// Whether the finder has room to float; where it hasn't, the keys
    /// go back to normal with a note to say why.
    pub(super) fn floats(&mut self) -> bool {
        if self.sought().is_none() {
            return false;
        }
        let fits = finder::fits(self.columns, self.rows.saturating_sub(1));
        if !fits {
            self.modes
                .stand(&["no room to find in a window this small"]);
        }
        fits
    }

    /// Keeps the choice on its cell as the node's cells change, and
    /// asks for that cell's session again where its record moved, since
    /// what it keeps above its prompt may have moved with it.
    pub(super) fn found_again(&mut self) {
        if self.sought().is_none() {
            return;
        }
        let was = self.finding.choice.cell(&self.finding.found).cloned();
        self.find();
        self.finding.choice.settle(&self.finding.found);
        if was.as_ref() != self.finding.choice.cell(&self.finding.found) {
            self.finding.looked = None;
        }
        self.look();
    }

    /// Forgets what a finder held once none floats, so one floated
    /// again asks the node anew and shows nothing as old as the last.
    pub(super) fn settled(&mut self) {
        if self.sought().is_none() {
            self.finding = Finding::default();
        }
    }

    /// Whether a key is the window's own while a cell is being opened:
    /// Return held is the Return that chose it, and any other key
    /// pressed says Joel has moved on, so the cell asked for is left
    /// unopened and the key does what it would.
    pub(super) fn waits(&mut self, event: &Event) -> bool {
        let Event::Key(key) = event else {
            return false;
        };
        if self.opening.is_none() || key.kind == KeyEventKind::Release {
            return false;
        }
        if key.code == KeyCode::Enter {
            return true;
        }
        self.opening = None;
        false
    }

    /// Asks the node for the session of the cell the choice rests on,
    /// once for each cell it comes to rest on.
    fn look(&mut self) {
        let chosen = self.finding.choice.cell(&self.finding.found);
        let address = chosen.map(|cell| cell.address.clone());
        if address == self.finding.looked {
            return;
        }
        self.finding.looked = address;
        if let Some(cell) = chosen {
            // A thread that has gone leaves the preview at what the
            // list says, which is still true.
            let _ = self.asks.send(Asked::Look(cell.clone()));
        }
    }

    /// Opens the cell the choice rests on: the one already here by
    /// giving its keys back, and another by asking the node how it's
    /// joined, which the window hears as it's answered.
    pub(super) fn open_chosen(&mut self) {
        let Some(cell) = self.finding.choice.cell(&self.finding.found).cloned() else {
            return;
        };
        self.finding = Finding::default();
        if cell.address == self.cell.address {
            // Back at its newest, as every way back to the cell is.
            self.joined.scroll(Scroll::Bottom);
            self.modes.give_back(Some(KeyCode::Enter));
            return;
        }
        let opening = format!("opening {}", cell.name);
        self.modes.stand(&[&opening]);
        self.opening = Some(cell.address.clone());
        if self.asks.send(Asked::Join(cell)).is_err() {
            self.opening = None;
            self.modes.stand(&["nothing is left to ask the node"]);
        }
    }

    /// Takes the node's answer about one cell. How a cell is joined is
    /// acted on only while the window still waits to open that cell: an
    /// answer that comes after Joel has pressed another key is of
    /// something he no longer asks, and changes nothing under him.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn answered(&mut self, answered: Answered) -> io::Result<()> {
        match answered {
            Answered::Seen(address, session) => {
                if self.finding.looked.as_deref() == Some(&address) {
                    // A session the node couldn't give is asked for
                    // again the next time the choice is looked at.
                    if session.is_none() {
                        self.finding.looked = None;
                    }
                    self.finding.seen = session.map(|session| (address, session));
                }
            }
            Answered::Words(cell, words) => {
                if self.opening.as_deref() != Some(&cell.address) {
                    return Ok(());
                }
                self.opening = None;
                match words {
                    Ok(words) => self.swap(*cell, &words)?,
                    Err(failure) => {
                        // Why nothing joins it is the failure's own
                        // first line.
                        let what = failure.json(false)["what"]
                            .as_str()
                            .unwrap_or("that cell couldn't be opened")
                            .to_owned();
                        self.modes.stand(&[&what]);
                    }
                }
            }
        }
        Ok(())
    }

    /// Joins another cell in this one's place. The join left hangs up
    /// as a closed terminal does and its cell runs on; whatever it says
    /// after that is of a join the window no longer holds, and is heard
    /// as nothing. The terminal's title follows the cell, until the
    /// cell's own program sets one.
    fn swap(&mut self, cell: Cell, words: &[String]) -> io::Result<()> {
        let join = self.join + 1;
        let tell = self.tell.clone();
        let joined = Joined::start(words, self.joined.size(), move |said| {
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Cell(join, said));
        });
        match joined {
            Ok(joined) => {
                self.join = join;
                self.joined = joined;
                self.cell = cell;
                self.went = None;
                self.last = None;
                // Return chose it, and held past here is still that.
                self.modes.give_back(Some(KeyCode::Enter));
                queue!(self.out, SetTitle(one_line(&self.cell.name)))?;
            }
            Err(why) => {
                // In two parts, so a narrow line still says the first.
                let failed = format!("{} couldn't be joined", cell.name);
                self.modes.stand(&[&failed, &why.to_string()]);
            }
        }
        Ok(())
    }

    /// Draws the finder over the cell where one floats, and says where
    /// its caret stands.
    pub(super) fn float(&self, frame: &mut Frame) -> Option<Caret> {
        let typed = self.sought()?;
        let chosen = self.finding.choice.cell(&self.finding.found);
        let seen = self
            .finding
            .seen
            .as_ref()
            .filter(|(address, _)| chosen.is_some_and(|cell| cell.address == *address));
        let shows = Shows {
            typed,
            found: &self.finding.found,
            all: self.finding.all,
            chosen: self.finding.choice.at(),
            seen: seen.map(|(_, session)| session),
        };
        finder::draw(frame, self.rows.saturating_sub(1), &shows, &self.theme)
    }
}
