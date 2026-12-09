//! What the node answers the window that floats a finder: the session
//! of the cell its choice rests on, how a cell it asked to open is
//! joined, since when the cells that need Joel have, and what every
//! cell's session keeps above its prompt, which is asked for as the
//! finder comes to list it and again as the node's cells change under
//! that list. What it last said of those lines is held while that
//! finder floats, until it says again, so they are as the node listed
//! them then. What the cells wrote is no answer of the node's: it is
//! read from this machine's own logs as often, and taken here as the
//! node's answers are.

use std::io::{self, Write};
use std::time::Instant;

use serde_json::Value;
use terminal_kit::layout::{cut, width};

use super::super::Window;
use super::{NAMED, SHORT};
use crate::cells;
use crate::finder::Lists;
use crate::reach::{Answered, Asked};
use crate::wrote::Written;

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
            Answered::Waited(wants, since) => self.waited(wants, since),
            Answered::Lines(sessions) => self.gathered(sessions),
            Answered::Wrote(written) => self.recalled(written),
            Answered::Closed { asked, unasked } => self.closed(asked, unasked.len()),
            Answered::Reopened(shut, opened) => self.reopened(shut, &opened),
            Answered::Words(cell, words) => {
                if self.opening.as_deref() != Some(&cell.address) {
                    return Ok(());
                }
                self.opening = None;
                self.modes.answered(Instant::now());
                match words {
                    Ok(words) => self.swap(*cell, &words)?,
                    Err(failure) => {
                        // What stopped it and why are the failure's
                        // own, and a narrow line says the first part
                        // alone: so where the failure's runs long, as
                        // one that names a socket does, a short part
                        // goes before it.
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
                    }
                }
            }
        }
        Ok(())
    }

    /// Asks the node what every cell's session keeps above its prompt,
    /// where a finder floats on the list that searches them, on the
    /// one that counts that list's rows or on a quest's cells, which
    /// a word typed searches so: each time he comes to one of them,
    /// and as the node's cells change under them. Asked on a
    /// thread of its own, what's asked gives way to what's asked
    /// after it, so a node that is slow is waited on once.
    pub(in crate::window) fn read_lines(&mut self) {
        // A finder put away is forgotten, and so lists neither.
        if matches!(
            self.finding.lists,
            Lists::Search | Lists::All | Lists::Quest
        ) {
            // A thread that has gone leaves the lines as last read.
            let _ = self.gathers.send(Asked::Lines);
            // What the cells wrote is searched beside what they say,
            // and read as often: each log from where it was left.
            let sessions = cells::sessions(&self.held).into_iter();
            let _ = self
                .recalls
                .send(sessions.map(|cell| cell.session).collect());
        }
    }

    /// Takes the node's answer: its sessions with their lines, which
    /// the list is found over again at once, the choice staying on
    /// its row. A node that didn't say leaves what it last said. An
    /// answer that comes once the finder is put away is of a list
    /// nobody reads and is let go, though it come between the two
    /// keys that float the next: that one holds nothing as old.
    fn gathered(&mut self, sessions: Option<Vec<Value>>) {
        if let Some(sessions) = sessions.filter(|_| self.sought().is_some()) {
            self.finding.lines = Some(sessions);
            self.found_again();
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
}
