//! The pieces a session's landings make, and whether Joel has seen one.
//! His rule of 6 December is on what reaches him, not on how many merges
//! brought it: on 14 December one session landed the page of open work
//! in fifteen changes, each mending what a review found in the last, and
//! the count of landings in a row read fifteen misses where one thing
//! had been delivered. On 15 December the line's steerer ruled that a
//! chain of heads on one piece is one landing, seen once the piece is
//! on his machine and something of his opens it.
//!
//! Two landings in a row by one session are one piece where their
//! merges moved a file in common, the files unlike changes share left
//! out (`shared`). On the day to 06:22Z on 15 December that folded the
//! fifteen to two pieces and another session's eight mends of one probe
//! to one, and left a session's eleven unlike changes at seven. It tells
//! a piece by its place, not by what was meant: a session that lands
//! unlike things in one file reads as one piece, so each piece is said
//! with how many landings it holds and when it began, and one that
//! never leaves a file is seen on its line. A landing whose merge isn't
//! known, as one outside core's main, is a piece of its own.
//!
//! A piece gave him something where one of its landings says what, as
//! a landing does. It is seen, too, once every landing of it has
//! reached his machine and he has opened, after that, a look its
//! session laid on his list: the one record there is of his opening
//! anything. It is held to when the look was opened and not when it was
//! laid, since a look pointed at again keeps the time of its first
//! laying; so a look laid before the piece reached him, on whatever it
//! was, sees the piece if he opens it after. A page he opens by a press
//! leaves no record yet, so such a piece is seen only by its landing's
//! words.

use std::collections::{BTreeMap, BTreeSet};

use super::{ITS_CHANGES, Landing};
use crate::hour::measures::queues::span;

/// How many changes a piece names before counting the rest.
const CHANGES_NAMED: usize = 2;

/// How many pieces a run names before counting the rest.
const PIECES_NAMED: usize = 3;

/// A look a session laid on his list that he opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    /// The address of the session that laid it.
    pub by: String,
    /// When he opened it, in seconds.
    pub at: i64,
}

/// What the hour knows of the day's landed changes beyond their notes,
/// each change by its name as a landing holds it. One of which nothing
/// is known joins no piece and is never seen by a look.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Known {
    /// The files each change's merge moved.
    pub moved: BTreeMap<String, BTreeSet<String>>,
    /// When each change reached his machine, in seconds.
    pub reached: BTreeMap<String, i64>,
    /// The looks he opened.
    pub opened: Vec<Opened>,
}

/// Whether `file` is one unlike changes move, which makes no two of
/// them one piece: a folder's list of checks and a check's description,
/// a guide, a lock or the flake, and the documents.
fn shared(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    let listed = [
        "checks.nix",
        "AGENTS.md",
        "README.md",
        "flake.nix",
        "flake.lock",
        "Cargo.lock",
    ];
    listed.contains(&name) || file.starts_with("docs/") || file.starts_with("check-descriptions/")
}

impl Known {
    /// Whether the merges of `one` change and `other` moved a file in
    /// common that unlike changes don't share.
    fn one_piece(&self, one: &str, other: &str) -> bool {
        let (Some(one), Some(other)) = (self.moved.get(one), self.moved.get(other)) else {
            return false;
        };
        one.intersection(other).any(|file| !shared(file))
    }

    /// When the last of `changes` reached his machine, in seconds, if
    /// every one has.
    fn all_on(&self, changes: &[String]) -> Option<i64> {
        changes
            .iter()
            .map(|change| self.reached.get(change).copied())
            .collect::<Option<Vec<i64>>>()?
            .into_iter()
            .max()
    }
}

/// Landings in a row by one session that are one piece, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Its changes, newest first.
    pub changes: Vec<String>,
    /// When the note that landed its newest was sent, in milliseconds.
    pub newest: i64,
    /// When the note that landed its oldest was sent, in milliseconds.
    pub oldest: i64,
    /// Whether one of its landings says what it gave him.
    gave: bool,
}

impl Piece {
    fn of(landing: &Landing) -> Self {
        Piece {
            changes: vec![landing.change.clone()],
            newest: landing.at,
            oldest: landing.at,
            gave: landing.gave.words().is_some(),
        }
    }

    fn take(&mut self, older: &Landing) {
        self.changes.push(older.change.clone());
        self.oldest = older.at;
        self.gave |= older.gave.words().is_some();
    }

    /// Whether Joel has seen it: every landing of it has reached his
    /// machine, and he opened a look of its session's, `by`, after the
    /// last did.
    fn seen(&self, by: &str, known: &Known) -> bool {
        known.all_on(&self.changes).is_some_and(|on| {
            known
                .opened
                .iter()
                .any(|look| look.by == by && look.at >= on)
        })
    }

    /// The piece as a run's line says it at `now`, in seconds: how many
    /// landings it holds, when it began, and its first few changes.
    fn said(&self, now: i64) -> String {
        let ago = span((now - self.oldest / 1000).max(0));
        let holds = match self.changes.len() {
            1 => format!("1 landing {ago} ago"),
            many => format!("{many} landings begun {ago} ago"),
        };
        let named: Vec<&str> = self
            .changes
            .iter()
            .take(CHANGES_NAMED)
            .map(String::as_str)
            .collect();
        match self.changes.len().saturating_sub(CHANGES_NAMED) {
            0 => format!("{holds} ({})", named.join(", ")),
            rest => format!("{holds} ({} and {rest} more)", named.join(", ")),
        }
    }
}

/// One session's pieces in a row that gave him nothing to see, newest
/// first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub by: String,
    pub pieces: Vec<Piece>,
}

impl Row {
    /// The run's length and whose it is, without its pieces.
    fn whose(&self) -> String {
        match self.pieces.len() {
            1 => format!("1 piece in a row by {}", self.by),
            many => format!("{many} pieces in a row by {}", self.by),
        }
    }

    /// The run as the card names it at `now`, in seconds: its length,
    /// whose it is, and its pieces as [`Row::named`] says them.
    #[must_use]
    pub fn line(&self, now: i64) -> String {
        format!("{}{ITS_CHANGES}{}", self.whose(), self.named(now))
    }

    /// The run's first few pieces at `now`, in seconds, newest first,
    /// each with its landings and how long ago it began, the rest
    /// counted.
    #[must_use]
    pub fn named(&self, now: i64) -> String {
        let named: Vec<String> = self
            .pieces
            .iter()
            .take(PIECES_NAMED)
            .map(|piece| piece.said(now))
            .collect();
        match self.pieces.len().saturating_sub(PIECES_NAMED) {
            0 => named.join("; "),
            1 => format!("{} and 1 more piece", named.join("; ")),
            rest => format!("{} and {rest} more pieces", named.join("; ")),
        }
    }
}

/// The pieces `said` makes, newest first: the landings of one session
/// that say what they gave him, nothing or something, newest first.
fn pieces(said: &[&Landing], known: &Known) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut last: Option<&Landing> = None;
    for landing in said {
        match (pieces.last_mut(), last) {
            (Some(piece), Some(newer)) if known.one_piece(&newer.change, &landing.change) => {
                piece.take(landing);
            }
            _ => pieces.push(Piece::of(landing)),
        }
        last = Some(landing);
    }
    pieces
}

/// Each session's run of one or more pieces, the longest first, from
/// `landings` in the order they landed, whatever repository each landed
/// in: his rule is a session's, not a repository's. A landing no line
/// says anything of is passed over, in no piece and between none. A run
/// ends at the newest piece that gave him something or that he has
/// seen, so a session whose newest piece did has none.
#[must_use]
pub fn rows(landings: &[Landing], known: &Known) -> Vec<Row> {
    let mut streams: BTreeMap<&str, Vec<&Landing>> = BTreeMap::new();
    for landing in landings.iter().rev().filter(|one| one.gave.said()) {
        streams
            .entry(landing.by.as_str())
            .or_default()
            .push(landing);
    }
    let mut rows: Vec<Row> = streams
        .into_iter()
        .map(|(by, said)| Row {
            by: by.to_owned(),
            pieces: pieces(&said, known)
                .into_iter()
                .take_while(|piece| !piece.gave && !piece.seen(by, known))
                .collect(),
        })
        .filter(|row| !row.pieces.is_empty())
        .collect();
    // Sorting is stable, so runs of one length stay by session.
    rows.sort_by_key(|row| std::cmp::Reverse(row.pieces.len()));
    rows
}

#[cfg(test)]
mod tests;
