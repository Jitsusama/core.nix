//! The moves a machine holds, asked of its node and answered in the
//! lines `mycelium timings --moves` prints.
//!
//! The command reads the folders of the account that runs it. A
//! session on a worker machine runs as an account of its own, whose
//! folders hold no timings, so it read nothing and printed nothing.
//! Its node reads the same folders the command reads at home, so the
//! session asks its node ([`Asked`]), and that node asks the machine
//! that made it, which holds every machine's lines. Whichever node
//! reads writes the lines itself ([`Kept::said`]), so what a worker
//! prints is what the same command prints at home. A node answers
//! at the ask and keeps, counts and reads nothing for it between
//! asks.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Held;
use crate::made::Book;
use crate::timings::Log;

/// An ask of a node for the moves it holds a line of over the last
/// `hours`, from 1 to [`Asked::HOURS_MOST`]: hours past that are
/// refused whole, never cut to fit. It names nothing else, and an
/// ask that says a word this build doesn't read is refused, since a
/// later word would narrow what is read and a node that dropped it
/// would answer more than was asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    /// How many hours back to read.
    pub hours: u16,
    /// The machine that asks, as the end of its link with this one
    /// says; absent where a session asks for itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl Asked {
    /// The most hours one ask reads: the days a machine keeps its
    /// timings ([`crate::timings::KEPT_DAYS`]), past which no line
    /// is kept to read.
    pub const HOURS_MOST: u16 = 336;

    /// Whether its hours are from 1 to [`Self::HOURS_MOST`].
    #[must_use]
    pub const fn within(&self) -> bool {
        1 <= self.hours && self.hours <= Self::HOURS_MOST
    }

    /// What an ask of hours outside its bounds is refused with, by
    /// the machine `here`.
    #[must_use]
    pub fn past(&self, here: &str) -> String {
        format!(
            "{here} says the moves of 1 to {} hours, and was asked for {}: ask for hours \
             within that",
            Self::HOURS_MOST,
            self.hours
        )
    }
}

/// What the asker of a machine's moves is told where the end of the
/// link reaching `other` never said it hands the ask on, or that
/// end's node doesn't know it: it is from before the ask, and was
/// asked nothing.
#[must_use]
pub fn from_before(other: &str) -> String {
    format!(
        "{other} runs a node from before this ask, so it was asked nothing of the moves it \
         holds"
    )
}

/// What the asker of a machine's moves is told where the link here
/// that reaches `machine` never said it carries the ask: it was
/// started before the ask, and was handed nothing.
#[must_use]
pub fn link_from_before(machine: &str) -> String {
    format!(
        "{machine}'s link here is from before this ask, so {machine} was asked nothing of \
         the moves it holds"
    )
}

/// Whether `why`, what came back for an ask of `machine`'s moves,
/// says a build there or a link here is from before the ask
/// ([`from_before`], [`link_from_before`]), so that machine read
/// nothing for it.
#[must_use]
pub fn is_from_before(machine: &str, why: &str) -> bool {
    why == from_before(machine) || why == link_from_before(machine)
}

/// The moves a node holds a line of, as it answers [`Asked`]: the
/// lines `mycelium timings --moves` prints, written by the node that
/// read them. It says at most [`Said::MOST`] moves, the newest, and
/// how many older ones it left out, so an answer of every hour
/// asked never passes a line of a socket or a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    /// The machine whose node read them.
    pub by: String,
    /// The one line of them all, those left out counted in it; left
    /// out where there were none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    /// A line a move, oldest first.
    #[serde(default)]
    pub moves: Vec<String>,
    /// How many older moves the answer leaves out.
    #[serde(default, skip_serializing_if = "is_none")]
    pub left_out: usize,
    /// Whether they are the moves the asker's own machine's node
    /// holds and no other machine's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alone: bool,
    /// Why they are that node's alone, in one sentence, where they
    /// are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Whether `count` is none, so an answer that leaves nothing out
/// doesn't say so.
// Serde hands a field by reference.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde's signature")]
const fn is_none(count: &usize) -> bool {
    *count == 0
}

impl Said {
    /// The most moves one answer says: the machine that made the
    /// workers held 79 over a day and 140 over its fourteen when
    /// this was set, so nearly twice the most it has held.
    pub const MOST: usize = 256;

    /// The longest line an answer says, in bytes: a move of the most
    /// steps a line keeps is under half of it.
    pub const LINE_MOST: usize = 8 * 1024;

    /// Whether this answer is one a node of this build would write:
    /// no more moves than [`Self::MOST`], no line past
    /// [`Self::LINE_MOST`], and none that holds a control character,
    /// which a line a terminal prints never does. A node holds what
    /// another machine answered to it before it passes any on.
    #[must_use]
    pub fn bounded(&self) -> bool {
        let plain =
            |line: &String| line.len() <= Self::LINE_MOST && !line.chars().any(char::is_control);
        self.moves.len() <= Self::MOST && self.line.iter().chain(&self.moves).all(plain)
    }
}

/// Where a machine keeps what its moves are read from.
#[derive(Debug, Clone)]
pub struct Kept {
    /// Its timings.
    pub timings: Log,
    /// Its quests' scratch folders.
    pub scratch: PathBuf,
    /// The book of the machines it made.
    pub book: Book,
    /// The folder its node keeps what each machine told it of its
    /// carries in.
    pub told: PathBuf,
    /// The folder its node keeps how the carries that went to each
    /// machine it made landed in ([`super::landed::TOLD`]).
    pub landed: PathBuf,
    /// Its name.
    pub machine: String,
}

impl Kept {
    /// What the machine `machine` keeps under `state`, the folder of
    /// `realm`'s node, and in the scratch folders that account
    /// shares.
    #[must_use]
    pub fn under(state: &Path, realm: &str, machine: String) -> Self {
        Self {
            timings: Log::at(state.join(crate::timings::FOLDER)),
            scratch: crate::place::shares(state).scratch,
            book: Book::at(state.join("made.jsonl")).of_realm(realm),
            told: state.join("claims"),
            landed: state.join(super::landed::TOLD),
            machine,
        }
    }

    /// The moves that ended over the `hours` before `now` that this
    /// machine holds a line of, as it says them. They are read from
    /// its folders alone, and nothing is kept of the read.
    ///
    /// # Errors
    ///
    /// When its timings can't be read, or `hours` before `now` is no
    /// time.
    pub fn said(&self, hours: u16, now: &jiff::Zoned) -> io::Result<Said> {
        let until = now.timestamp();
        let since = until
            .checked_sub(jiff::SignedDuration::from_hours(i64::from(hours)))
            .map_err(io::Error::other)?;
        let own = self
            .timings
            .carries(since.to_zoned(now.time_zone().clone()).date())?;
        let held = Held {
            own: &own,
            scratch: &self.scratch,
            machine: &self.machine,
            made: &self.made(),
            told: &self.told,
            landed: &self.landed,
        };
        let moves = super::read(&held, (since, until));
        let left_out = moves.len().saturating_sub(Said::MOST);
        Ok(Said {
            by: self.machine.clone(),
            line: super::said(&moves, hours),
            moves: moves[left_out..].iter().map(super::Move::said).collect(),
            left_out,
            alone: false,
            why: None,
        })
    }

    /// The machines its book says it made, let go since or not, with
    /// those of a make that names no realm. None where the book
    /// can't be read: a machine is then named only as this one,
    /// which costs the one line a name and no more.
    fn made(&self) -> BTreeSet<String> {
        let Ok(standing) = self.book.standing() else {
            return BTreeSet::new();
        };
        let stands = standing.made.iter().chain(&standing.unnamed);
        let stands = stands.map(|made| made.machine.clone());
        stands.chain(standing.let_go).collect()
    }
}
