//! The window's side of the finder: what it holds while one floats, the
//! node asked for the cell its choice rests on, and the cell chosen
//! opened in the window's place.

use std::io::Write;

use crossterm::event::KeyCode;
use serde_json::Value;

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

    /// Keeps the choice on its cell as the node's cells change.
    pub(super) fn found_again(&mut self) {
        if self.sought().is_none() {
            return;
        }
        self.find();
        self.finding.choice.settle(&self.finding.found);
        self.look();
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
            self.modes.give_back(Some(KeyCode::Enter));
            return;
        }
        let opening = format!("opening {}", cell.name);
        self.modes.stand(&[&opening]);
        if self.asks.send(Asked::Join(cell)).is_err() {
            self.modes.stand(&["nothing is left to ask the node"]);
        }
    }

    /// Takes the node's answer about one cell.
    pub(super) fn answered(&mut self, answered: Answered) {
        match answered {
            Answered::Seen(address, session) => {
                if self.finding.looked.as_deref() == Some(&address) {
                    self.finding.seen = session.map(|session| (address, session));
                }
            }
            Answered::Words(cell, Ok(words)) => self.swap(*cell, &words),
            Answered::Words(_, Err(failure)) => {
                // Why nothing joins it is the failure's own first line.
                let what = failure.json(false)["what"]
                    .as_str()
                    .unwrap_or("that cell couldn't be opened")
                    .to_owned();
                self.modes.stand(&[&what]);
            }
        }
    }

    /// Joins another cell in this one's place. The join left hangs up
    /// as a closed terminal does and its cell runs on; whatever it says
    /// after that is of a join the window no longer holds, and is heard
    /// as nothing.
    fn swap(&mut self, cell: Cell, words: &[String]) {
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
                self.modes.give_back(None);
            }
            Err(why) => {
                let failed = format!("{} couldn't be joined: {why}", cell.name);
                self.modes.stand(&[&failed]);
            }
        }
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
