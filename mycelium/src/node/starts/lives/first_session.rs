//! The first session that named a start's hold, kept on the start.
//!
//! A start is answered as its holder holds, and whoever asked for a
//! cell by it heard nothing of whether a session came to stand in
//! that hold: the namings the book keeps ([`super::names`]) say
//! which sessions named it, and neither when nor the address any
//! goes by. So the first session a start keeps as naming its hold
//! is kept on that start with the address it goes by and when the
//! book was told: once a start, and only of a start that kept no
//! session before. The book's file says it on a line of its own,
//! `{"first": {"machine", "held", "session", "address", "at"}}`,
//! appended as a naming is; a file written whole says it as its
//! start's `first_session`, and the `start` kind's record says it
//! under the same name ([`super::listed`]). A session that names a
//! hold a start already keeps a session of is no first, so a start
//! kept before the book wrote any gains none.
//!
//! A judgement tells the book each session by its id alone
//! ([`Starts::names`]), so the book notes there which namings were a
//! start's first, and the node, which holds each session's address,
//! has them kept after ([`Starts::keeps_first`]). The address is its
//! presence's own word, as the id is, and proves nothing.

use std::io::Write;

use serde::{Deserialize, Serialize};

use super::Hold;
use super::names::Line;
use crate::node::starts::{Book, Kept, Starts};
use crate::wire::Maker;

/// The most first namings the book holds noted and not kept: a node
/// keeps them at the judgement that noted them, so more wait only
/// where nothing asks them kept, and the oldest go.
const WAIT_MOST: usize = 64;

/// The first session that named a start's hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstSession {
    /// The session's id.
    pub session: String,
    /// The address it goes by.
    pub address: String,
    /// When the book was told it names the hold, in milliseconds
    /// since the epoch.
    pub at: i64,
}

/// What the book's file says of a hold's first naming, on a line of
/// its own.
#[derive(Debug, Serialize, Deserialize)]
pub(in crate::node::starts) struct First {
    machine: String,
    held: String,
    #[serde(flatten)]
    named: FirstSession,
}

/// A start whose hold a session named first, as the node tells
/// whoever asked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) struct Stood {
    /// The machine the hold is on.
    pub machine: String,
    /// The hold's id there.
    pub held: String,
    /// The session that named it.
    pub first: FirstSession,
    /// When the start was asked, in milliseconds since the epoch.
    pub asked_at: i64,
    /// The cell that asked the start, where it began a cell a cell
    /// asked for.
    pub asked_by: Option<String>,
    /// What the start was named.
    pub title: Option<String>,
}

impl Stood {
    /// The whole seconds from the start's asking to the book's
    /// being told of its first session: none where the clock ran
    /// back between them.
    pub(in crate::node) fn after_s(&self) -> i64 {
        self.first.at.saturating_sub(self.asked_at).max(0) / 1000
    }
}

impl Book {
    /// Notes each of `first`, a hold and the session a start of it
    /// kept as its first at a judgement, for the node to have kept
    /// with that session's address, [`WAIT_MOST`] at the most.
    pub(super) fn notes_first(&mut self, first: Vec<((&str, &str), &str)>) {
        let noted = &mut self.past.first;
        for ((machine, held), session) in first {
            noted.push(((machine.to_owned(), held.to_owned()), session.to_owned()));
        }
        let over = noted.len().saturating_sub(WAIT_MOST);
        noted.drain(..over);
    }

    /// Reads back a first naming the file holds, onto the newest
    /// start of its hold read so far, where that start says none.
    pub(super) fn first_back(&mut self, first: First) {
        let First {
            machine,
            held,
            named,
        } = first;
        if let Some(start) = self.newest_of(&(machine, held)) {
            start.first_session.get_or_insert(named);
        }
    }
}

impl Starts {
    /// Keeps each first naming the judgements told since noted
    /// ([`Starts::names`]) on the newest start of its hold, with the
    /// address `goes_by` answers of its session and `now`; tells the
    /// file by a line for each, in one write, and the watchers of
    /// the starts listed. One whose session `goes_by` answers no
    /// address of, or one that could be none, is kept nowhere.
    /// Answers each kept.
    pub(in crate::node) fn keeps_first<'a>(
        &self,
        goes_by: impl Fn(&str) -> Option<&'a str>,
        now: i64,
    ) -> Vec<Stood> {
        let mut book = self.lock();
        let noted = std::mem::take(&mut book.past.first);
        let (mut stood, mut lines) = (Vec::new(), String::new());
        for (hold, session) in noted {
            let address = goes_by(&session).filter(|address| crate::forage::is_address(address));
            let Some(address) = address else {
                continue;
            };
            let Some(start) = book.newest_of(&hold) else {
                continue;
            };
            let first = FirstSession {
                session,
                address: address.to_owned(),
                at: now,
            };
            start.first_session = Some(first.clone());
            let one = stands(start, &hold, first.clone());
            let (machine, held) = hold;
            let first = First {
                machine,
                held,
                named: first,
            };
            // Words alone, which are always a line.
            lines.push_str(&serde_json::to_string(&Line::First(first)).unwrap_or_default());
            lines.push('\n');
            stood.push(one);
        }
        if !stood.is_empty() {
            self.write_first(&mut book, &lines);
            book.past.told.tell();
        }
        stood
    }

    /// Appends `lines`, a line for each first naming kept, to the
    /// book's file.
    fn write_first(&self, book: &mut Book, lines: &str) {
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .and_then(|mut file| file.write_all(lines.as_bytes()));
        match written {
            Ok(()) => book.written += lines.len() as u64,
            Err(error) => said!(
                "the first session to name a hold isn't kept in {}: {error}. The start keeps \
                 it while this node runs, and the file says it when it is next written whole",
                self.file.display()
            ),
        }
    }
}

/// What the node tells of `start`, the newest of `hold`, as `first`
/// names that hold first. It names a cell to tell only of a start
/// this node was asked itself: one relayed here is in the book of
/// the node that relayed it too, which tells its asker, so the
/// asker hears of it once.
fn stands(start: &Kept, hold: &Hold, first: FirstSession) -> Stood {
    let asked_by = match start.asked_by() {
        Some(Maker::Cell(cell)) if start.relayed_from.is_none() => Some(cell),
        _ => None,
    };
    Stood {
        machine: hold.0.clone(),
        held: hold.1.clone(),
        first,
        asked_at: start.at,
        asked_by,
        title: start.title.clone(),
    }
}
