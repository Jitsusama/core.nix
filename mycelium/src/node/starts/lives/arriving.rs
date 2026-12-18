//! The word the book keeps of a carried session's arrival, from the
//! moment the id of its hold is made.
//!
//! A start's line is kept once its holder has answered, so a node
//! that ends between asking the holder and that answer keeps no
//! line of the start. Begun again, it can say neither when the
//! start was asked here nor under which hold, and the machine the
//! session left, which was never answered, asks after the arrival
//! by its session alone. A session that stood here before then
//! reads as present for good, and runs on neither machine.
//!
//! So the node makes the id of each hold through the book
//! ([`Starts::mints`]), and of a carried session's arrival whose
//! relaying node says it kept the carry the book keeps a word
//! before it answers the id, which is before any holder is asked:
//! the hold, the session, the machine that relayed it, and when,
//! by this machine's clock. A start says its carry was kept only
//! over a link a key proved, asked by that link's end, and only
//! such an arrival is asked after by the node that relayed it, so
//! no other start lays a word.
//!
//! The file says each on a line of its own, `{"arriving":
//! {"machine", "held", "session", "relayed_from", "at"}}`,
//! appended as a start's is and, like every line here, not
//! synced: what a node wrote before it was killed the file holds,
//! and a machine that loses power may lose it. Read back, a
//! line is held as it was laid, and a file written whole says each
//! word held, ahead of its starts. A node from before these lines
//! passes each over, as it does any line it can't read as a start,
//! and a file it writes again says none.
//!
//! One word is held for a session and the machine that relayed it,
//! the one laid last. A word goes once one is laid more than
//! [`ASKED_FOR`] after it, since no carry is asked after for
//! longer, and once [`MOST`] were laid after it. A word let go, as
//! one never laid, leaves an ask after its arrival answered as a
//! book that keeps no word answers it.
//!
//! A word is no start. It is held apart from the book's lines, so
//! nothing that reads them reads it: not who started a hold, what
//! the hold is called or sprouted from, what counts toward an
//! hour, nor what is listed.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use super::names::Line;
use crate::node::starts::{Book, HOUR, Starts};
use crate::wire::{Start, Unbegun};

/// The most words the book holds, the oldest laid going first, so
/// arrivals relayed without end fill no book.
const MOST: usize = 1024;

const _: () = assert!(
    MOST == 1024,
    "the pages tell this number, so change them with it"
);

/// How long a word outlasts one laid after it, in milliseconds: a
/// day, as long as a carry is asked after.
const ASKED_FOR: i64 = 24 * HOUR;

/// The longest name of a machine a word keeps, in bytes, as a
/// start's line keeps of the machine that relayed it.
const MACHINE_MOST: usize = 128;

/// The word of one arrival: the hold whose id this node made for
/// it, the session it brings, the machine that relayed it, and
/// when the id was made, in milliseconds since the epoch by this
/// machine's clock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::node::starts) struct Word {
    machine: String,
    held: String,
    session: String,
    relayed_from: String,
    at: i64,
}

impl Word {
    /// Whether it names a session and a hold of no more bytes than
    /// an ask after an arrival may, and machines within
    /// [`MACHINE_MOST`]: the session and the machine that relayed
    /// it are another machine's words, and a line read back is
    /// whatever the file holds.
    fn fits(&self) -> bool {
        let named = |name: &str| (1..=MACHINE_MOST).contains(&name.len());
        (1..=Unbegun::SESSION_MOST).contains(&self.session.len())
            && (1..=Unbegun::HELD_MOST).contains(&self.held.len())
            && named(&self.machine)
            && named(&self.relayed_from)
    }

    /// Whether it is of an arrival of `session` that `from`
    /// relayed. A machine's name is matched as the arrival's own
    /// words are matched to the machine relaying them, whatever
    /// its case.
    fn is_of(&self, session: &str, from: &str) -> bool {
        self.session == session && self.relayed_from.eq_ignore_ascii_case(from)
    }

    /// The line the book's file says it by.
    fn line(&self) -> String {
        // Words alone, which are always a line.
        let line = serde_json::to_string(&Line::Arriving(self.clone())).unwrap_or_default();
        line + "\n"
    }
}

/// The words a book holds, in the order they were laid.
#[derive(Debug, Default)]
pub(super) struct Words(VecDeque<Word>);

impl Words {
    /// Holds `word`, the newest laid, letting go the word of the
    /// same session and relaying machine before it, each laid more
    /// than [`ASKED_FOR`] before it, and the oldest past [`MOST`].
    fn hold(&mut self, word: Word) {
        let since = word.at.saturating_sub(ASKED_FOR);
        (self.0).retain(|one| one.at >= since && !one.is_of(&word.session, &word.relayed_from));
        self.0.push_back(word);
        while self.0.len() > MOST {
            self.0.pop_front();
        }
    }
}

impl Book {
    /// Reads back a word the file holds, as it was laid; one that
    /// names more than a word may is passed over.
    pub(super) fn arriving_back(&mut self, word: Word) {
        if word.fits() {
            self.past.arriving.hold(word);
        }
    }

    /// The line of each word held, in the order they were laid, as
    /// a file written whole opens.
    pub(in crate::node::starts) fn arriving_written(&self) -> String {
        self.past.arriving.0.iter().map(Word::line).collect()
    }
}

impl Starts {
    /// Makes the id of the hold `start` is about to begin on
    /// `here`. Where `start` is a carried session's arrival from
    /// another machine whose relaying node says it kept the carry,
    /// the book keeps its word first, in its file and in hand, so
    /// the word stands before any holder is asked to hold under the
    /// id. A word the file can't be given is said in the log and
    /// kept in hand, and the id is answered all the same: the start
    /// is the session's way onto this machine.
    #[must_use]
    pub fn mints(&self, start: &Start, here: &str) -> String {
        let held = crate::hold::new_id();
        let kept = start.arrival_kept.said();
        let relayed =
            |arrives: &crate::carry::Arrives<'_>| kept && !arrives.from.eq_ignore_ascii_case(here);
        let Some(arrives) = crate::carry::arrives(&start.command).filter(relayed) else {
            return held;
        };
        let word = Word {
            machine: here.to_owned(),
            held: held.clone(),
            session: arrives.session.to_owned(),
            relayed_from: arrives.from.to_owned(),
            at: jiff::Timestamp::now().as_millisecond(),
        };
        if !word.fits() {
            return held;
        }
        let mut book = self.lock();
        if let Err(error) = self.appends(&mut book, &word.line()) {
            said!(
                "the word of the arrival of \"{}\" that {} relayed isn't kept in {}: {error}. \
                 Its start goes on. This node keeps the word while it runs, and the file says \
                 it when it is next written whole",
                word.session.escape_debug(),
                word.relayed_from.escape_debug(),
                self.file.display()
            );
        }
        book.past.arriving.hold(word);
        held
    }

    /// The hold on `here` whose id this node made for the arrival
    /// of `session` that `from` relayed, the one it made last, and
    /// when it made it, in milliseconds since the epoch: none where
    /// the book holds no word of one.
    #[must_use]
    pub fn arriving(&self, session: &str, from: &str, here: &str) -> Option<(String, i64)> {
        let book = self.lock();
        let mut newest = book.past.arriving.0.iter().rev();
        let word = newest.find(|word| word.machine == here && word.is_of(session, from))?;
        Some((word.held.clone(), word.at))
    }
}
