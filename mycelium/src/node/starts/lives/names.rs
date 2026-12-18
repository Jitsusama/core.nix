//! The sessions that name a hold, kept on the hold's newest start.
//!
//! A start's ask names no session it begins, since a new pi makes
//! its own id, so the book learns it from what names the hold: the
//! node tells it each session it holds a presence of and the hold
//! that session names, and the book keeps the session on the newest
//! start of that hold, newest first, [`SESSIONS_MOST`] at the most;
//! past that, a session takes the place of the one named longest
//! ago that the node holds no presence of any more, but on a start
//! that began strict, which lets go of none.
//! A session carried on to a hold the book never started is then
//! found by the start that began it ([`Starts::strictest`]).
//!
//! The hold a session named first is the one it is kept on. A start
//! of another hold it names later keeps it only where that start
//! says it brought the session in or back ([`first`]); a later
//! naming no start says so of is said once in the log and kept
//! nowhere, so a presence written under a session's id has no
//! start keep that session by naming a hold.
//!
//! The file says each naming once, on a line of its own,
//! `{"names": {"machine", "held", "session"}}`, appended as a start
//! is, so no kept line is written again for one. Read back, such a
//! line adds its session to the newest start of its hold above it,
//! in the place of the one its `in_place_of` names where it has one;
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

use super::arriving::Word;
use super::ended::EndedOn;
use super::first::{self, NamedFirst};
use super::first_session::First;
use super::{Hold, hold_of, landed, landed_as};
use crate::declared::Kind;
use crate::node::starts::{Book, Kept, Starts};

/// The most sessions a start keeps as naming its hold: a program
/// held may begin a session anew without leaving its hold, any
/// number of times in the hold's life, so past this many a start
/// keeps those the node holds a presence of ahead of the others,
/// and of the others those named last.
const SESSIONS_MOST: usize = 8;

const _: () = assert!(
    SESSIONS_MOST == 8,
    "the pages and the log's line tell this number, so change them with it"
);

/// The most bytes of a session's id the book keeps. An id is its
/// presence's own word, so one longer is kept nowhere.
const ID_MOST: usize = crate::wire::Secret::SESSION_MOST;

/// What the book's file says on a line of its own, apart from a
/// start's: a naming, how a hold ended ([`super::ended`]), the
/// first session to name a hold, or a word of an arrival.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(in crate::node::starts) enum Line {
    /// A session names a hold.
    Names(Names),
    /// A hold a start began ended.
    Ended(EndedOn),
    /// A session named a hold first ([`super::first_session`]).
    First(First),
    /// The id of an arrival's hold was made ([`super::arriving`]).
    Arriving(Word),
}

/// The hold named and the session that names it, with the session
/// whose place on the start it took, where it took one.
#[derive(Debug, Serialize, Deserialize)]
pub(in crate::node::starts) struct Names {
    machine: String,
    held: String,
    session: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    in_place_of: Option<String>,
}

/// A naming the book kept at a judgement, for its file: the hold,
/// the session, and the session it let go for it, if any.
type Naming<'a> = ((&'a str, &'a str), &'a str, Option<String>);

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
#[derive(Debug, Clone, PartialEq, Eq)]
enum Told {
    /// The start keeps it already.
    Kept,
    /// The start keeps it from now, the newest of its sessions.
    Added,
    /// The start keeps it from now, the newest of its sessions, in
    /// the place of this one, which it let go.
    Took(String),
    /// The start keeps the most it may, and not it.
    Over,
    /// A start of another hold keeps it, named before this one,
    /// and the start doesn't say it brought it in or back: it
    /// keeps what it has.
    Later,
}

/// Has `start` keep `session` as the newest of those that name its
/// hold, where it doesn't yet. A start that keeps the most lets go
/// of the one named longest ago that is not among `present`, the
/// sessions the node holds a presence of, and keeps `session` in
/// its place; where each it keeps is present, or none is told to
/// be, or it lets go of none ([`lets_go`]), it keeps what it has.
/// So does one told a session that named another hold before its
/// own (`later`), unless it says it brought that session in or
/// back ([`first::brought`]).
fn tells(start: &mut Kept, session: &str, present: Option<&BTreeSet<&str>>, later: bool) -> Told {
    if start.session.iter().any(|kept| kept == session) {
        return Told::Kept;
    }
    if later && !first::brought(start, session) {
        return Told::Later;
    }
    if start.session.len() < SESSIONS_MOST {
        start.session.insert(0, session.to_owned());
        return Told::Added;
    }
    let present = present.filter(|_| lets_go(start));
    let gone = |kept: &String| present.is_some_and(|here| !here.contains(kept.as_str()));
    let Some(at) = start.session.iter().rposition(gone) else {
        return Told::Over;
    };
    let let_go = start.session.remove(at);
    start.session.insert(0, session.to_owned());
    Told::Took(let_go)
}

/// Whether `start` lets go of a session it keeps for a later one
/// of its hold. One that began strict lets go of none: a session
/// it keeps reads as strict by it, and one let go would read by a
/// looser start of whichever hold it ran in next.
fn lets_go(start: &Kept) -> bool {
    start.began_in() < Kind::Strict
}

/// Reads a naming back onto `start`: `session` kept as the newest,
/// in the place of `old` where the line says one, `start` keeps
/// it and lets go of any ([`lets_go`]), and as a plain naming
/// where not.
fn tells_back(start: &mut Kept, session: &str, old: Option<&str>) {
    let place = |one: &str| start.session.iter().position(|kept| kept == one);
    if place(session).is_some() {
        return;
    }
    if let Some(at) = old.filter(|_| lets_go(start)).and_then(place) {
        start.session.remove(at);
    }
    // A line of the file is a naming the book kept, on whatever
    // rule it kept by then, so it is kept again as it reads.
    tells(start, session, None, false);
}

impl Book {
    /// The newest start of `hold`, to change: the one past the
    /// bound, else the last within it.
    pub(super) fn newest_of(&mut self, hold: &Hold) -> Option<&mut Kept> {
        if self.past.kept.contains_key(hold) {
            return self.past.kept.get_mut(hold);
        }
        let landed_so = |one: &&mut Kept| landed_as(one, hold);
        self.kept.iter_mut().rev().find(landed_so)
    }

    /// Reads back what the file says on a line of its own: a
    /// naming, how a hold ended ([`Book::ended_back`]), a first
    /// naming, or a word of an arrival ([`Book::arriving_back`]).
    pub(in crate::node::starts) fn said_back(&mut self, line: Line) {
        match line {
            Line::Names(names) => self.named_back(names),
            Line::Ended(on) => self.ended_back(on),
            Line::First(first) => self.first_back(first),
            Line::Arriving(word) => self.arriving_back(word),
        }
    }

    /// Reads back a naming the file holds: its session is kept on
    /// the newest start of its hold read so far, as [`Starts::names`]
    /// kept it when it wrote the line.
    fn named_back(&mut self, names: Names) {
        let Names {
            machine,
            held,
            session,
            in_place_of,
        } = names;
        if !kept_id(&session) {
            return;
        }
        if let Some(start) = self.newest_of(&(machine, held)) {
            tells_back(start, &session, in_place_of.as_deref());
        }
    }

    /// Tells the log of each of `later`, a hold a session names, the
    /// session and the hold it named before, that no start of the
    /// later hold keeps it: once of each session while it is among
    /// `present`, those the node holds a presence of.
    fn says_later(&mut self, present: &BTreeSet<&str>, later: Vec<((&str, &str), &str, Hold)>) {
        (self.past.later).retain(|said| present.contains(said.as_str()));
        for ((machine, held), session, (first_machine, first_held)) in later {
            if !self.past.later.insert(session.to_owned()) {
                continue;
            }
            said!(
                "the session {session:?} names {machine}'s hold {held}, and this node's book \
                 of starts keeps it on a start of {first_machine}'s hold {first_held}, which \
                 it named before, and on no start of {machine}'s hold {held}, whose newest \
                 start doesn't say it brought {session:?} in or back. Nothing was changed: \
                 {session:?} is found by the starts that keep it and by those of the hold \
                 it is asked in. This is said once of each session while this node holds \
                 its presence."
            );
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
    /// it names, where the book has one and doesn't keep it yet, in
    /// the place of one present no more where the start keeps the
    /// most, and the file is told so by one line for each, in one
    /// write. Each start that keeps a session told here has its own
    /// hold counted as named now, whichever hold the session names,
    /// so [`Starts::lives`], told after, lets no such start go.
    /// A session that named another hold before the one it names
    /// now is kept as it was, unless the newest start of this one
    /// says it brought the session in or back, and the log is told
    /// so once of each session while the node holds its presence.
    /// Answers each session a start kept the most without, each it
    /// keeps being present, the first the book meets for its hold
    /// while it holds a start of that hold.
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
        let mut named = NamedFirst::of(book.lines(), &present);
        let (mut added, mut over, mut later) = (Vec::new(), Vec::new(), Vec::new());
        let mut firsts = Vec::new();
        let mut tell = |start: &mut Kept, at: usize| {
            let (hold, sessions) = &naming[at];
            for session in sessions {
                let before = named.before(session, *hold).cloned();
                let unnamed = start.session.is_empty() && start.first_session.is_none();
                let let_go = match tells(start, session, Some(&present), before.is_some()) {
                    Told::Added => {
                        if unnamed {
                            firsts.push((*hold, *session));
                        }
                        None
                    }
                    Told::Took(let_go) => Some(let_go),
                    Told::Over => {
                        over.push((*hold, *session));
                        continue;
                    }
                    Told::Later => {
                        later.extend(before.map(|first| (*hold, *session, first)));
                        continue;
                    }
                    Told::Kept => continue,
                };
                added.push((*hold, *session, let_go));
                named.keeps(session, *hold);
            }
        };
        // A start that keeps each session told of its hold already is
        // left as it is, and any other is told on a copy that takes
        // its place only where the telling changed it. So a judgement
        // that names nothing new borrows no start to change, and what
        // was read of the starts stands ([`crate::node::starts::landed`]).
        let mut told = |start: &Kept, at: usize| {
            let keeps = |session: &&str| start.session.iter().any(|kept| kept == session);
            if naming[at].1.iter().all(keeps) {
                return None;
            }
            let mut anew = start.clone();
            tell(&mut anew, at);
            Some(anew).filter(|anew| anew != start)
        };
        // The newest start of a hold is the one past the bound, else
        // the last within it.
        let mut found = vec![false; naming.len()];
        let (mut past, mut within) = (Vec::new(), Vec::new());
        for (at, (hold, _)) in naming.iter().enumerate() {
            let hold = (hold.0.to_owned(), hold.1.to_owned());
            if let Some(start) = book.past.kept.get(&hold) {
                found[at] = true;
                past.extend(told(start, at).map(|anew| (hold, anew)));
            }
        }
        for (place, start) in book.kept.iter().enumerate().rev() {
            let told_at = |hold| naming.binary_search_by(|told| told.0.cmp(&hold)).ok();
            let Some(at) = landed(start).and_then(told_at) else {
                continue;
            };
            if !std::mem::replace(&mut found[at], true) {
                within.extend(told(start, at).map(|anew| (place, anew)));
            }
        }
        for (hold, anew) in past {
            book.past.kept.insert(hold, anew);
        }
        for (place, anew) in within {
            book.kept[place] = anew;
        }
        let names_one = |one: &&Kept| {
            one.session
                .iter()
                .any(|kept| present.contains(kept.as_str()))
        };
        let stands: Vec<Hold> = book.lines().filter(names_one).filter_map(hold_of).collect();
        (book.past.named).extend(stands.into_iter().map(|hold| (hold, now)));
        self.write_namings(&mut book, &added);
        book.notes_first(firsts);
        book.says_later(&present, later);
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
    fn write_namings(&self, book: &mut Book, added: &[Naming<'_>]) {
        if added.is_empty() {
            return;
        }
        let mut lines = String::new();
        for ((machine, held), session, in_place_of) in added {
            let names = Names {
                machine: (*machine).to_owned(),
                held: (*held).to_owned(),
                session: (*session).to_owned(),
                in_place_of: in_place_of.clone(),
            };
            // Words alone, which are always a line.
            let line = serde_json::to_string(&Line::Names(names)).unwrap_or_default();
            lines.push_str(&line);
            lines.push('\n');
        }
        if let Err(error) = self.appends(book, &lines) {
            said!(
                "a session's naming of a hold isn't kept in {}: {error}. The start keeps it \
                 while this node runs, and the file says it when it is next written whole",
                self.file.display()
            );
        }
    }

    /// Appends `lines` to the book's file in one write, and counts
    /// them as written where they were.
    pub(super) fn appends(&self, book: &mut Book, lines: &str) -> std::io::Result<()> {
        let mut file = (std::fs::OpenOptions::new().create(true).append(true)).open(&self.file)?;
        file.write_all(lines.as_bytes())?;
        book.written += lines.len() as u64;
        Ok(())
    }
}
