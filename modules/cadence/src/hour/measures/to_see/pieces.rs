//! The pieces a session's landings make, and whether Joel has seen one.
//! His rule of 6 December is on what reaches him, not on how many merges
//! brought it: on 14 December one session landed the page of open work
//! in fifteen changes, each mending what a review found in the last, and
//! the count of landings in a row read fifteen misses where one thing
//! had been delivered. On 15 December the line's steerer ruled that a
//! chain of heads on one piece is one landing, seen once the piece is
//! on his machine and something of his opens it.
//!
//! Two landings in a row by one session that gave him nothing are one
//! piece where their merges moved a file in common, the files unlike
//! changes share left out (`shared`). A piece is a chain: each landing
//! of it shares a file with the one before, and its first and last may
//! share none, as heads that each mend what the last one left do. In
//! the day to 07:27Z on 15 December that folded the fifteen, by then
//! thirteen in the day, to one piece and another session's eight mends
//! of one probe to one. It tells a piece by its place, not by what was meant, so a session that
//! lands unlike things in one file reads as one piece. Two things keep
//! such a session in sight. A piece holds no more than [`PIECE_HOLDS`]
//! landings, the next beginning another, so no session lands without
//! end in one place and is counted once. And each piece is said with
//! how many landings it holds and when it began, on the card for a run
//! past his rule and in `cadence landed` for every run. A landing whose
//! merge isn't known, as one outside core's main, is a piece of its
//! own.
//!
//! A run is a session's pieces back from its newest landing to the
//! first that says what it gave him, or that he has seen. Either ends
//! the run and is in no piece of it: the quiet landings after it join
//! none of it, however they chain to it by file, or one page said or
//! seen once would clear every mend after it, and a mend of a page he
//! saw would join the page, make it unseen, and bring back every piece
//! before it. Mends of a page he was given are one piece in a row, not
//! none.
//!
//! He has seen a quiet landing once it has reached his machine and he
//! has opened, after that, a look its session laid on his list, the one
//! record there is of his opening anything: a look that stands opened,
//! or that left his list by his opening it, or by his answering it
//! where it says when he opened it (`known`). It
//! rests on what sessions leave in the looks' folder, which any of them
//! can write, as the count rests on their landings' own words; the
//! landing that ends a run so is said in the hour's journal with the
//! look that saw it ([`ended_seen`]), and in `cadence landed`, so a
//! wrong one can be found. It is held to when the look
//! was opened and not when it was laid, since a look pointed at again
//! keeps the time of its first laying; so a look laid before the
//! landing reached him, on whatever it was, sees it if he opens it
//! after. A look that waits on his answer, opened in the launcher, says
//! when the launcher opened it, and that is the time read on the
//! machine it was opened on. The launcher writes it at his press, and
//! at an Open walked to from outside it too, which any program of his
//! can ask, so it is the launcher's time and no proof of a key of his
//! (`Opened::in_launcher`). A look that only shows says that time too,
//! but only
//! until a session's clock resolves it and writes its own time over
//! it, so its time can move later between two hours. Any other
//! look's time is a session's clock's, a
//! minute late or, with no session of his running, as late as the next
//! one's start (`known`), so such a look opened just before a change
//! reached him can read as opened after. So can a look carried from
//! another machine of his, which comes without the launcher's time: what carries
//! it keeps the clock's stamp alone, or none, and it is then stamped
//! where it arrives.
//! A look pointed at again stands unopened, and a look's file
//! goes with its quest, so a landing seen one hour can count again a
//! later one: the count errs towards counting. A page he opens by a
//! press leaves no record yet, so such a landing is seen only by its
//! words.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{ITS_CHANGES, Landing};
use crate::hour::measures::misses::PACKAGES;
use crate::hour::measures::queues::span;

/// The most landings one piece holds: the length of the chain his
/// rule's steerer ruled one piece on 15 December, fifteen heads of one
/// page. A session past it in one place begins another piece, so its
/// thirty-first quiet landing in a day is a third piece, past his rule.
pub const PIECE_HOLDS: usize = 15;

/// How many changes a piece names before counting the rest.
const CHANGES_NAMED: usize = 2;

/// How many pieces a run names before counting the rest.
const PIECES_NAMED: usize = 3;

/// A look a session laid on his list that its file says was opened,
/// which is read as his opening it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    /// The address of the session that laid it.
    pub by: String,
    /// When its file says it was opened, in seconds.
    pub at: i64,
    /// Which look it is: its id, whole, as its file says it.
    pub look: String,
    /// The state its file says it is in.
    pub state: String,
    /// The field of its file its time was read from.
    pub field: &'static str,
}

/// What follows an id said short of its whole, so the word isn't taken
/// for the file's name.
const CUT: &str = "...";

/// How many characters of a look's id a person or a journal is told.
const ID_SAID: usize = 64;

/// A `word` of a look's file as a line for a person or the hour's
/// journal may say it: its first letters, digits, dashes, dots and
/// lines under, [`ID_SAID`] at most with [`CUT`] after where it held
/// more, each other character a `?`. A look's file is any session's to
/// write, so no word of one is said as it stands.
#[must_use]
pub fn short(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-._".contains(c);
    let said: String = word
        .chars()
        .take(ID_SAID)
        .map(|c| if plain(c) { c } else { '?' })
        .collect();
    if word.chars().nth(ID_SAID).is_some() {
        said + CUT
    } else {
        said
    }
}

impl Opened {
    /// Whether its time is the launcher's: a look that stands opened,
    /// read by the `resolvedAt` the launcher wrote as it opened it. Any
    /// other time is a session's clock's, which can run late (`known`).
    /// It is the launcher's word that the look was opened there, not
    /// that a key of his opened it: the launcher settles a look so at
    /// his press and at an Open walked to from outside it alike
    /// (`lookSeenOpened` in modules/quickshell/launcher/Now.qml), and a
    /// walk is any program of his to ask. So it is said as marked
    /// opened in the launcher, never as his press, until the
    /// launcher's record of his presses is read.
    ///
    /// It is the file's word and no more. What writes that time is
    /// the to-do daemon, for whatever asks its socket to settle a look
    /// as opened (`settle_look` in modules/to-do); the launcher is the
    /// one thing in this tree that asks, and a session that asked the
    /// same, or wrote the file itself, would read alike. So it tells
    /// which look is said and how, and nothing is to be decided by it.
    #[must_use]
    pub fn in_launcher(&self) -> bool {
        self.state == "opened" && self.field == "resolvedAt"
    }

    /// Whether its time is when a session resolved it as seen, and no
    /// time of its opening: a look that only shows, which a session
    /// resolves once it has been opened, at its clock's tick or as an
    /// answer of his reaches it, writing its own time over the
    /// launcher's. Its file holds no stamp of its opening that reads,
    /// so it isn't said as stamped. It is told by the state and the
    /// field alone, which rests on what `known`'s `shown_at` reads: a
    /// resolved look's `resolvedAt` only where it left as seen, and an
    /// answered one's never. A case of `known`'s holds the two
    /// together, from a look's file to the words.
    fn resolved_seen(&self) -> bool {
        self.state == "resolved" && self.field == "resolvedAt"
    }

    /// How the look's time is said, `when` being the words for when,
    /// by what its file holds: as marked as opened in the launcher
    /// where the time is the launcher's; as resolved as seen by a
    /// session where it is that and no time of an opening
    /// (`resolved_seen`); and else as stamped as opened by a session's
    /// clock. Either session's time is said as one that can run late,
    /// so it isn't taken for when the look was opened. The hour's journal
    /// and `cadence landed` both say it with these words, so the two
    /// can't come to date a look two ways.
    #[must_use]
    pub fn opened_said(&self, when: &str) -> String {
        if self.in_launcher() {
            format!("was marked as opened in the launcher {when}")
        } else if self.resolved_seen() {
            format!(
                "was resolved as seen {when} by a session, a time that follows its \
                 opening and can run late"
            )
        } else {
            format!("was stamped as opened {when}, by a session's clock, which can run late")
        }
    }

    /// The look's id as a line for a person or the hour's journal may
    /// say it ([`short`]). The folder's reader hands over only a
    /// look whose id is its file's name, of letters, digits, dashes and
    /// lines under (`looks::own`), so from the folder this holds only
    /// the id's length; the letters are held here too for a look's text
    /// read another way. A script is given the id whole, since JSON
    /// holds any of it on one line.
    #[must_use]
    pub fn named(&self) -> String {
        short(&self.look)
    }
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
/// a guide, the flake and the lists of modules and the `lib` outputs it
/// reads from beside it, lines of the flake until 17 December, a
/// program's list of what it builds on and any
/// lock of one, and the documents: the tree's, a folder's own, and a
/// program's page of what good is, which each of its measures moves. A
/// file many unlike changes move that is none of these, as a program's
/// one long source file, still joins them: no list names those, which
/// is why a piece is said with its landings.
fn shared(file: &str) -> bool {
    let (folders, name) = file.rsplit_once('/').unwrap_or(("", file));
    let listed = [
        "checks.nix",
        "AGENTS.md",
        "README.md",
        "flake.nix",
        "darwin-modules.nix",
        "home-modules.nix",
        "lib-outputs.nix",
        "nixos-modules.nix",
        "Cargo.toml",
        "good.md",
    ];
    let lock = Path::new(name)
        .extension()
        .is_some_and(|kind| kind.eq_ignore_ascii_case("lock"));
    let apart = ["docs", "check-descriptions"];
    listed.contains(&name)
        || PACKAGES.contains(&name)
        || lock
        || folders.split('/').any(|folder| apart.contains(&folder))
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

    /// The look by which Joel has seen the `change` that `by` landed:
    /// of that session's he opened once the change had reached his
    /// machine, the first the launcher dated, or the first of any
    /// where it dated none. None where it hasn't reached it, or he
    /// opened none after it did. The launcher's time is the surer of
    /// the two kinds ([`Opened::in_launcher`]) against a clock that
    /// runs late, so a landing is said as resting on a clock's stamp
    /// only where no look the launcher dated shows it too. It is no
    /// surer against a session, which can write either kind: each look
    /// that shows the landing makes it seen by itself, so which is
    /// said changes no count. Two alike in kind and time are told by
    /// their ids, so the one said doesn't turn on the folder's order.
    #[must_use]
    pub fn seen_by(&self, by: &str, change: &str) -> Option<&Opened> {
        let on = self.reached.get(change)?;
        self.opened
            .iter()
            .filter(|look| look.by == by && look.at >= *on)
            .min_by_key(|look| (!look.in_launcher(), look.at, look.look.as_str()))
    }

    /// Whether Joel has seen the `change` that `by` landed
    /// ([`Known::seen_by`]).
    #[must_use]
    pub fn seen(&self, by: &str, change: &str) -> bool {
        self.seen_by(by, change).is_some()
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
}

impl Piece {
    fn of(landing: &Landing) -> Self {
        Piece {
            changes: vec![landing.change.clone()],
            newest: landing.at,
            oldest: landing.at,
        }
    }

    fn take(&mut self, older: &Landing) {
        self.changes.push(older.change.clone());
        self.oldest = older.at;
    }

    /// Whether `older`, which landed straight before its oldest,
    /// `newer`, is of this piece by what is `known`: it has room, and
    /// their merges moved a file in common.
    fn holds(&self, newer: &Landing, older: &Landing, known: &Known) -> bool {
        self.changes.len() < PIECE_HOLDS && known.one_piece(&newer.change, &older.change)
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

/// Each session's landings among `landings`, in the order they landed,
/// that say what they gave him, nothing or something, newest first.
fn streams(landings: &[Landing]) -> BTreeMap<&str, Vec<&Landing>> {
    let mut streams: BTreeMap<&str, Vec<&Landing>> = BTreeMap::new();
    for landing in landings.iter().rev().filter(|one| one.gave.said()) {
        streams
            .entry(landing.by.as_str())
            .or_default()
            .push(landing);
    }
    streams
}

/// How many of `said`, the landings of the session `by` newest first,
/// are in its run: those before the first that gave him something or
/// that he has seen, which ends it.
fn in_run(said: &[&Landing], by: &str, known: &Known) -> usize {
    said.iter()
        .position(|one| one.gave.words().is_some() || known.seen(by, &one.change))
        .unwrap_or(said.len())
}

/// The pieces of the run `said` ends in, newest first, where `said` is
/// the landings of the session `by`, newest first.
fn run(said: &[&Landing], by: &str, known: &Known) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut last: Option<&Landing> = None;
    for landing in &said[..in_run(said, by, known)] {
        match (pieces.last_mut(), last) {
            (Some(piece), Some(newer)) if piece.holds(newer, landing, known) => {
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
/// ends at the newest landing that gave him something or that he has
/// seen, so a session whose newest landing did has none.
#[must_use]
pub fn rows(landings: &[Landing], known: &Known) -> Vec<Row> {
    let mut rows: Vec<Row> = streams(landings)
        .into_iter()
        .map(|(by, said)| Row {
            by: by.to_owned(),
            pieces: run(&said, by, known),
        })
        .filter(|row| !row.pieces.is_empty())
        .collect();
    // Sorting is stable, so runs of one length stay by session.
    rows.sort_by_key(|row| std::cmp::Reverse(row.pieces.len()));
    rows
}

/// What is said of a landing read as seen, to a person and in the
/// hour's journal, after its change and its session: what it does to
/// that session's run. It is the point the run is counted from and
/// isn't said to end one, since the session can have landed after it
/// and have a row still. Both say it with these words, so neither
/// says of a row the other shows that it ended.
pub const SEEN_SAID: &str = "is read as seen, so that session's run is counted from after it";

/// A landing read as seen, which its session's run is counted from
/// after: the one the run read back from the session's newest stops
/// at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub change: String,
    /// The address of the session that landed it.
    pub by: String,
    /// When it reached his machine, in seconds.
    pub reached: i64,
    /// The look of that session's opened after, which saw it.
    pub look: Opened,
}

impl Seen {
    /// The landing as the hour's journal says it, each time in seconds
    /// as the journals it was read from give them, and the look by its
    /// id as one short word ([`Opened::named`]), with its state and the
    /// field its time is from, so a wrong read can be traced to the
    /// file. What it does to the run is said in the words `cadence
    /// landed` gives a person ([`SEEN_SAID`]): the run is the one read
    /// back from the session's newest landing, so what that session
    /// landed after this one still counts, and the landing isn't said
    /// to end anything. How the look is dated is said in that
    /// command's words too ([`Opened::opened_said`]): marked as opened
    /// in the launcher, which is the file's word and no more, or by a
    /// session's clock, and never that he opened it or that the
    /// launcher wrote the time, since neither is proof of a key of
    /// his and a session can write either ([`Opened::in_launcher`]).
    #[must_use]
    pub fn journal(&self) -> String {
        let Opened {
            state, field, at, ..
        } = &self.look;
        let look = self.look.named();
        let opened = self.look.opened_said(&format!("after, at {at}"));
        format!(
            "{} by {} {SEEN_SAID}: it reached his \
             machine at {} and the look {look} ({state}, by its {field}) {opened}, \
             each in seconds",
            self.change, self.by, self.reached
        )
    }
}

/// Each landing among `landings` that its session's run is counted
/// from after by his having seen it: the one landing the run, read
/// back from the session's newest, stopped at, not every one he has
/// seen, with when it reached his machine and the look that saw it.
/// A run cut short so leaves the card without a word, so a wrong one
/// could otherwise not be found.
#[must_use]
pub fn ended_seen(landings: &[Landing], known: &Known) -> Vec<Seen> {
    streams(landings)
        .into_iter()
        .filter_map(|(by, said)| {
            let ended = said.get(in_run(&said, by, known))?;
            // One that gave him something ended it by its words.
            let look = known
                .seen_by(by, &ended.change)
                .filter(|_| ended.gave.words().is_none())?;
            Some(Seen {
                change: ended.change.clone(),
                by: by.to_owned(),
                reached: *known.reached.get(&ended.change)?,
                look: look.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
