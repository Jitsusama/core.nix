//! The sessions that name a hold, kept on the hold's newest start.
//!
//! A start's ask names no session it begins, since a new pi makes
//! its own id, so the book learns it from what names the hold: the
//! node tells it each session it holds a presence of and the hold
//! that session names, and the book keeps the session on the newest
//! start of that hold, newest first, [`SESSIONS_MOST`] at the most.
//! A session carried on to a hold the book never started is then
//! found by the start that began it ([`Starts::strictest`]).
//!
//! The file says each naming once, on a line of its own,
//! `{"names": {"machine", "held", "session"}}`, appended as a start
//! is, so no kept line is written again for one. Read back, such a
//! line adds its session to the newest start of its hold above it;
//! a file written whole says the sessions as its start's `session`
//! and holds no such line. A node from before these lines passes
//! each over, as it does any line it can't read as a start.
//!
//! A start that keeps a session lives as long as the session does:
//! while the node holds that session's presence, on whichever
//! machine and naming whichever hold, the start's own hold counts as
//! named ([`super`]), so the line stands past the bound and for a
//! day after.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use serde::{Deserialize, Serialize};

use super::{Hold, hold_of, landed, landed_as};
use crate::node::starts::{Book, Kept, Starts};

/// The most sessions a start keeps as naming its hold: a program
/// held may begin a session anew without leaving its hold, and does
/// so a few times in a hold's life, never without end.
const SESSIONS_MOST: usize = 8;

const _: () = assert!(
    SESSIONS_MOST == 8,
    "the pages and the log's line tell this number, so change them with it"
);

/// The most bytes of a session's id the book keeps. An id is its
/// presence's own word, so one longer is kept nowhere.
const ID_MOST: usize = crate::wire::Secret::SESSION_MOST;

/// A naming as the book's file says it, on a line of its own.
#[derive(Debug, Serialize, Deserialize)]
pub(in crate::node::starts) struct Line {
    names: Names,
}

/// The hold named and the session that names it.
#[derive(Debug, Serialize, Deserialize)]
struct Names {
    machine: String,
    held: String,
    session: String,
}

/// A session that names a hold whose newest start keeps the most
/// sessions already, and not it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) struct Ninth {
    /// The machine the hold is on.
    pub machine: String,
    /// The hold's id there.
    pub held: String,
    /// The session the start doesn't keep.
    pub session: String,
}

/// Whether `session` is an id the book keeps: some bytes, and no
/// more than [`ID_MOST`].
fn kept_id(session: &str) -> bool {
    (1..=ID_MOST).contains(&session.len())
}

/// What became of a session told to a start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    /// The start keeps it already.
    Kept,
    /// The start keeps it from now, the newest of its sessions.
    Added,
    /// The start keeps the most it may, and not it.
    Over,
}

/// Has `start` keep `session` as the newest of those that name its
/// hold, where it doesn't yet and keeps fewer than the most.
fn tells(start: &mut Kept, session: &str) -> Told {
    if start.session.iter().any(|kept| kept == session) {
        return Told::Kept;
    }
    if start.session.len() >= SESSIONS_MOST {
        return Told::Over;
    }
    start.session.insert(0, session.to_owned());
    Told::Added
}

impl Book {
    /// The newest start of `hold`, to change: the one past the
    /// bound, else the last within it.
    fn newest_of(&mut self, hold: &Hold) -> Option<&mut Kept> {
        if self.past.kept.contains_key(hold) {
            return self.past.kept.get_mut(hold);
        }
        let landed_so = |one: &&mut Kept| landed_as(one, hold);
        self.kept.iter_mut().rev().find(landed_so)
    }

    /// Reads back a naming the file holds: its session is kept on
    /// the newest start of its hold read so far, as [`Starts::names`]
    /// kept it when it wrote the line.
    pub(in crate::node::starts) fn named_back(&mut self, line: Line) {
        let Names {
            machine,
            held,
            session,
        } = line.names;
        if !kept_id(&session) {
            return;
        }
        if let Some(start) = self.newest_of(&(machine, held)) {
            tells(start, &session);
        }
    }

    /// Whether a session past the most is yet to be said of `hold`.
    /// Before the first of a hold is noted, each hold noted that the
    /// book holds no start of any more is forgotten, so what it
    /// remembers is bounded by what it holds.
    fn notes_ninth(&mut self, hold: Hold) -> bool {
        if self.past.ninth.contains(&hold) {
            return false;
        }
        let known: BTreeSet<Hold> = self.lines().filter_map(hold_of).collect();
        self.past.ninth.retain(|noted| known.contains(noted));
        self.past.ninth.insert(hold)
    }
}

impl Starts {
    /// Tells the book each session the node holds a presence of at
    /// `now`, by its id, with the machine and hold it names where it
    /// names one. A session is kept on the newest start of the hold
    /// it names, where the book has one and doesn't keep it yet, and
    /// the file is told so by one line for each, in one write. Each
    /// start that keeps a session told here has its own hold counted
    /// as named now, whichever hold the session names, so
    /// [`Starts::lives`], told after, lets no such start go. Answers
    /// each session a start kept the most without, the first the
    /// book meets for its hold while it holds a start of that hold.
    pub(in crate::node) fn names<'a>(
        &self,
        sessions: impl IntoIterator<Item = (&'a str, Option<(&'a str, &'a str)>)>,
        now: i64,
    ) -> Vec<Ninth> {
        let mut present = BTreeSet::new();
        let mut naming: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
        for (session, hold) in sessions {
            if !kept_id(session) {
                continue;
            }
            present.insert(session);
            if let Some(hold) = hold {
                naming.entry(hold).or_default().push(session);
            }
        }
        // In the order of their holds, so a start is matched to its
        // place among them and no word of the start is held on to.
        let naming: Vec<((&str, &str), Vec<&str>)> = naming.into_iter().collect();
        let mut book = self.lock();
        let (mut added, mut over) = (Vec::new(), Vec::new());
        let mut tell = |start: &mut Kept, at: usize| {
            let (hold, sessions) = &naming[at];
            for session in sessions {
                match tells(start, session) {
                    Told::Added => added.push((*hold, *session)),
                    Told::Over => over.push((*hold, *session)),
                    Told::Kept => {}
                }
            }
        };
        // The newest start of a hold is the one past the bound, else
        // the last within it.
        let mut found = vec![false; naming.len()];
        for (at, (hold, _)) in naming.iter().enumerate() {
            let hold = (hold.0.to_owned(), hold.1.to_owned());
            if let Some(start) = book.past.kept.get_mut(&hold) {
                found[at] = true;
                tell(start, at);
            }
        }
        for start in book.kept.iter_mut().rev() {
            let place = |hold| naming.binary_search_by(|told| told.0.cmp(&hold)).ok();
            let Some(at) = landed(start).and_then(place) else {
                continue;
            };
            if !std::mem::replace(&mut found[at], true) {
                tell(start, at);
            }
        }
        let names_one = |one: &&Kept| {
            one.session
                .iter()
                .any(|kept| present.contains(kept.as_str()))
        };
        let stands: Vec<Hold> = book.lines().filter(names_one).filter_map(hold_of).collect();
        (book.past.named).extend(stands.into_iter().map(|hold| (hold, now)));
        self.write_namings(&mut book, &added);
        let mut ninths = Vec::new();
        for ((machine, held), session) in over {
            if book.notes_ninth((machine.to_owned(), held.to_owned())) {
                ninths.push(Ninth {
                    machine: machine.to_owned(),
                    held: held.to_owned(),
                    session: session.to_owned(),
                });
            }
        }
        ninths
    }

    /// Appends a line for each of `added` to the book's file, in one
    /// write so none interleaves with a start kept at once.
    fn write_namings(&self, book: &mut Book, added: &[((&str, &str), &str)]) {
        if added.is_empty() {
            return;
        }
        let mut lines = String::new();
        for ((machine, held), session) in added {
            let names = Names {
                machine: (*machine).to_owned(),
                held: (*held).to_owned(),
                session: (*session).to_owned(),
            };
            // Words alone, which are always a line.
            let line = serde_json::to_string(&Line { names }).unwrap_or_default();
            lines.push_str(&line);
            lines.push('\n');
        }
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .and_then(|mut file| file.write_all(lines.as_bytes()));
        match written {
            Ok(()) => book.written += lines.len() as u64,
            Err(error) => said!(
                "a session's naming of a hold isn't kept in {}: {error}",
                self.file.display()
            ),
        }
    }
}
