//! What the node answers the window that floats a finder: the session
//! of the cell its choice rests on, how a cell it asked to open is
//! joined, since when the cells that need Joel have, and what every
//! cell's session keeps above its prompt, which is asked for as the
//! finder comes to list it and again as the node's cells change under
//! that list. What it last said of those lines is held while that
//! finder floats, until it says again, so they are as the node listed
//! them then. What the cells wrote is read from this machine's own
//! logs as often, and taken here as the node's answers are; a cell
//! with no log here is asked of the node, once a word is typed to
//! look for in what it wrote (far.rs).

use std::io::{self, Write};
use std::time::Instant;

use serde_json::Value;
use terminal_kit::Failure;
use terminal_kit::layout::{cut, width};

use super::super::Window;
use super::{NAMED, SHORT};
use crate::cells::{self, Cell};
use crate::far::{Ask, Told};
use crate::finder::{self, Lists};
use crate::quests;
use crate::reach::{Answered, Asked};
use crate::wrote::{self, Written};

/// Whether the node is asked what every session keeps above its
/// prompt while a finder shows `lists`: one that searches them or
/// counts what such a search lists, one of what cells point him
/// at, and the cells that need him, which are gone in to by what
/// their sessions ask (asking.rs). In any other, the list of
/// every cell among them, the lines it last said only grow older.
pub(super) fn listed(lists: Lists) -> bool {
    use Lists::{All, Look, Looks, Needing, Quest, Search};
    matches!(lists, Search | All | Quest | Looks | Look | Needing)
}

impl<Out: Write> Window<Out> {
    /// Takes the node's answer about one cell. How a cell is joined is
    /// acted on only while the window still waits to open that cell: an
    /// answer that comes after Joel has pressed another key is of
    /// something he no longer asks, and changes nothing under him.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(in crate::window) fn answered(&mut self, answered: Answered) -> io::Result<()> {
        match answered {
            Answered::Seen(id, session) => {
                if self.finding.looked.as_deref() == Some(&id) {
                    self.finding.unanswered = session.is_none();
                    self.finding.seen = session.map(|session| (id, session));
                }
            }
            Answered::Waited(wants, since, shows) => self.waited(wants, since, shows),
            Answered::Kept(kept) => self.answers_kept(kept),
            Answered::Lines(sessions) => self.gathered(sessions),
            Answered::States(sessions) => {
                self.hears_its_run(sessions.as_deref());
                self.buffers_states(sessions);
            }
            Answered::Wrote(written) => self.recalled(written),
            Answered::Unlogged(sessions) => {
                self.far.unlogged(sessions);
                self.found_again();
            }
            Answered::Far(ask, told) => self.recalled_afar(ask, told),
            Answered::Closed { asked, unasked } => self.closed(asked, unasked.len()),
            Answered::Reopened(shut, opened) => self.reopened(shut, &opened),
            Answered::Sprouted(from, asked, took, started) => {
                self.sprouted(&from, &asked, took.as_deref(), started);
            }
            Answered::Held(started, holder) => self.held_by(&started, holder.as_deref()),
            Answered::Places(typed, back, found) => self.modes.places_found(&typed, back, found),
            Answered::Fit(typed, found) => self.modes.places_fit(&typed, found),
            Answered::Silent(cell, silent) => self.joined_by(*cell, Err(silent), true)?,
            Answered::Words(cell, words) => self.joined_by(*cell, words, false)?,
        }
        Ok(())
    }

    /// Takes how the node says `cell` is joined: its `words`, or why
    /// nothing joins it, or why no word came of it where the node
    /// was `silent`, which is no answer about the cell.
    fn joined_by(
        &mut self,
        cell: Cell,
        words: Result<Vec<String>, Failure>,
        silent: bool,
    ) -> io::Result<()> {
        if self.opening.as_deref() != Some(&cell.address) {
            // No cell he asked for: the one shown, where its
            // session is waited for (rejoined.rs).
            return self.joins_again(&cell, words);
        }
        self.opening = None;
        self.rejoins.lets_go();
        self.modes.answered(Instant::now());
        let failure = match words {
            Ok(words) => return self.swap(cell, &words),
            Err(failure) => failure,
        };
        // No word from the node is no refusal: a turn is held on
        // this buffer for it.
        if silent && self.holds_the_turn(&cell, &failure) {
            return Ok(());
        }
        // What stopped it and why are the failure's own, and a
        // narrow line says the first part alone: so where the
        // failure's runs long, as one that names a socket does, a
        // short part goes before it.
        let said = failure.json(false);
        let what = said["what"].as_str().unwrap_or_default();
        let short = format!("can't open {}", cut(&cell.name, NAMED));
        let fits = !what.is_empty() && width(what) <= SHORT;
        let parts: Vec<&str> = [
            (!fits).then_some(short.as_str()),
            Some(what).filter(|what| !what.is_empty()),
            said["why"].as_str(),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.modes.stand(&parts);
        self.sees_gone(&cell.address, &failure);
        self.pass(&cell.address);
        // A window that was turning from a session that ended has
        // its other buffers still.
        self.turns_on(&cell.address, &parts);
        Ok(())
    }

    /// Asks the node what every cell's session keeps above its prompt,
    /// where a finder floats on the list that searches them, on the
    /// one that counts that list's rows, on a quest's cells, which
    /// a word typed searches so, or on what cells point him at, which
    /// the same answer holds: each time he comes to one of them,
    /// and as the node's cells change under them. Asked on a
    /// thread of its own, what's asked gives way to what's asked
    /// after it, so a node that is slow is waited on once. The
    /// lists of what cells point him at have no log read: nothing
    /// they show is in one, and a process's first read of this
    /// machine's logs is of every one of them whole.
    pub(in crate::window) fn read_lines(&mut self) {
        // A finder put away is forgotten, and so lists neither.
        let lists = self.finding.lists;
        let searches = matches!(lists, Lists::Search | Lists::All | Lists::Quest);
        if listed(lists) {
            // A thread that has gone leaves the lines as last read.
            let _ = self.gathers.send(Asked::Lines);
        }
        if searches {
            // What the cells wrote is searched beside what they say,
            // and read as often: each log from where it was left.
            let sessions = wrote::sessions(&cells::sessions(&self.held));
            let _ = self.recalls.send(sessions);
        }
    }

    /// Takes the node's answer: its sessions with their lines, which
    /// the list is found over again at once, the choice staying on
    /// its row. A node that didn't say leaves what it last said. An
    /// answer that comes once the finder is put away is of a list
    /// nobody reads and is let go, though it come between the two
    /// keys that float the next: that one holds nothing as old.
    /// Where no finder floats and a key of his came to the cell
    /// shown, the answer is what that cell
    /// points him at (finding/pointing.rs), read once; and where
    /// he asked for the answers to what that cell asks, it is
    /// those (finding/asking.rs); and where the row is to name
    /// them, it is those again, after what the cell points him at
    /// (finding/picks.rs).
    fn gathered(&mut self, sessions: Option<Vec<Value>>) {
        let shown = |address: Option<String>| address.as_deref() == Some(&self.cell.address);
        let came = shown(self.beheld.came.take());
        let asks = shown(self.beheld.asks.take()) && self.sought().is_none();
        let picks = self.beheld.picks.asked_of(&self.cell.address);
        let Some(sessions) = sessions else {
            if asks || picks == Some(true) {
                self.asks_unsaid();
            }
            return;
        };
        if self.sought().is_some() {
            self.finding.lines = Some(sessions);
            self.finding.stale = false;
            self.found_again();
            return;
        }
        if came {
            self.sees_what_it_came_for(&sessions);
        }
        if let Some(keyed) = picks {
            self.names_its_picks(&sessions, keyed);
        }
        if asks {
            self.floats_what_it_asks(sessions);
        }
    }

    /// Takes what the sessions wrote, as their logs hold it now,
    /// which a word typed is looked for in again at once, the choice
    /// staying on its row. It is kept whether or not a finder floats:
    /// the logs are read on from where they were left.
    fn recalled(&mut self, written: Written) {
        self.wrote = written;
        self.found_again();
    }

    /// Asks the node what the cells with no log on this machine
    /// wrote that holds the words typed, where a finder floats on a
    /// list that looks them up in what its cells wrote: the search
    /// across every cell, or one quest's cells. It is asked as the
    /// list is found, and only where what would be asked isn't what
    /// it was asked last: the same words of the same sessions. How
    /// many of those cells the words weren't looked for in is kept
    /// for the list to say, which no other list searches.
    pub(super) fn recalls_afar(&mut self) {
        self.finding.unsearched = 0;
        let lists = self.finding.lists;
        let Some(typed) = self.sought().map(str::to_owned) else {
            return;
        };
        if !matches!(lists, Lists::Search | Lists::Quest) {
            return;
        }
        let all = cells::sessions(&self.held);
        let alone = wrote::sessions(&all);
        let quest = self.finding.quest.as_ref().map(|(id, _)| id);
        // A quest's own list searches its cells alone, and its name
        // stands for none of them there, being every one's.
        let within = lists == Lists::Quest;
        let searched =
            |cell: &Cell| alone.contains(&cell.session) && (!within || Some(&cell.quest) == quest);
        let ordered = finder::matching(&all, "", &self.finding.order);
        let quests = quests::among(&ordered);
        let quested = |cell: &Cell| {
            let named = quests
                .iter()
                .find(|quest| !within && quest.id == cell.quest);
            named.map(|quest| quest.name.clone()).unwrap_or_default()
        };
        let cells: Vec<Cell> = all.iter().filter(|cell| searched(cell)).cloned().collect();
        if let Some(ask) = self.far.asks(&cells, &typed, quested) {
            // A thread that has gone leaves what it last answered.
            let _ = self.afar.send(ask);
        }
        self.finding.unsearched = self.far.unsearched(&cells, &typed);
    }

    /// Takes what the node answered of the cells with no log here,
    /// which a word typed is looked for in again at once, as what
    /// this machine's logs hold is.
    fn recalled_afar(&mut self, ask: Ask, told: Told) {
        self.far.told(ask, told);
        self.found_again();
    }
}
