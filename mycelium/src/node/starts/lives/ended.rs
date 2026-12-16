//! How the hold a start began ended, kept on the hold's newest start.
//!
//! A start is answered the moment its holder holds, so a program
//! that leaves a moment later ends a hold nobody is told of: no
//! session ever named it, so nothing shows that it began or that
//! it went. The node tells the book each hold it began that ended
//! ([`Starts::ended`]), and the book keeps how on the newest start
//! of that hold, where that start keeps no session
//! ([`super::names`]) and says no end yet: how long after its
//! holder held it, and the code its program left with or the
//! signal that ended it, where either was read ([`Ended::read`]).
//! A hold a session named is told of by that session's own end,
//! so its start keeps nothing here. A session is kept on a start
//! as the node judges its sessions, so one that names the hold
//! and is gone again between two judgements is read as none.
//!
//! The file says each end once, on a line of its own,
//! `{"ended": {"machine", "held", "after_ms"}}` with `"exit"` or
//! `"signal"` where one was read, appended as a start is, so no
//! kept line is written again for one. Read back, such a line says
//! the end of the newest start of its hold above it, by the same
//! rule; a file written whole says it as its start's `ended` and
//! holds no such line. A node from before these lines passes each
//! over, as it does any line it can't read as a start.
//!
//! A holder may end before the node has kept the line of the start
//! that began it, since that line is kept once the start is
//! answered. So an end told of a hold the book holds no start of
//! is held while a start is still landing, [`EARLY_MOST`] at the
//! most, the oldest going first, and is said on the line of the
//! start that lands as that hold, as the line is first written.
//! Once no start is landing each is let go, since no line is
//! coming for it. A hold begun again under an id the book holds a
//! start of, and ended before its new line is kept, is read as the
//! older start's.

use std::io::Write;
use std::process::ExitStatus;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::names::Line;
use super::{Hold, landed};
use crate::hold::outcome::Outcome;
use crate::node::starts::{Book, Kept, Starts};

/// The most ends the book holds for starts still landing: far past
/// the starts a node has landing at once, and each is a hold's name
/// and three numbers.
pub(super) const EARLY_MOST: usize = 64;

/// What the book holds of ends beside its starts.
#[derive(Debug, Default)]
pub(super) struct Ends {
    /// Those told of a hold the book held no start of, each while a
    /// start is still landing.
    early: Vec<(Hold, Ended)>,
    /// How many the file couldn't be told since it last took one. The
    /// log was told of the first of them alone.
    unwritten: u64,
}

/// How the hold a start began ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ended {
    /// How long after its holder held it, in milliseconds.
    pub after_ms: u64,
    /// The code it left with, where one was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<i32>,
    /// The signal that ended it, where one was read and no code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
}

impl Ended {
    /// How a hold ended `after` its holder held it. Where its holder
    /// `kept` an outcome, by that: the code its program left with,
    /// or the signal that ended it. Where it kept none, by how the
    /// holder itself ended, as `status` says, where that was read.
    /// A code is said alone, whatever signal is said beside it.
    #[must_use]
    pub fn read(kept: Option<&Outcome>, status: Option<ExitStatus>, after: Duration) -> Self {
        use std::os::unix::process::ExitStatusExt as _;

        let (exit, signal) = match kept {
            Some(kept) => (kept.code, kept.signal),
            None => (
                status.and_then(|status| status.code()),
                status.and_then(|status| status.signal()),
            ),
        };
        Self {
            after_ms: u64::try_from(after.as_millis()).unwrap_or(u64::MAX),
            exit,
            signal: signal.filter(|_| exit.is_none()),
        }
    }
}

/// An end as the book's file says it, on a line of its own: the hold
/// and how it ended.
#[derive(Debug, Serialize, Deserialize)]
pub(in crate::node::starts) struct EndedOn {
    machine: String,
    held: String,
    #[serde(flatten)]
    ended: Ended,
}

/// Whether `start` is said to have ended, where its hold did: it
/// began one, as a start refused didn't, no session named that hold,
/// and it says no end yet.
fn takes(start: &Kept) -> bool {
    start.refused.is_none() && start.session.is_empty() && start.ended.is_none()
}

impl Book {
    /// Reads back an end the file holds: the newest start of its hold
    /// read so far says it, by the rule [`Starts::ended`] kept it by
    /// when it wrote the line.
    pub(super) fn ended_back(&mut self, on: EndedOn) {
        let EndedOn {
            machine,
            held,
            ended,
        } = on;
        if let Some(start) = self
            .newest_of(&(machine, held))
            .filter(|start| takes(start))
        {
            start.ended = Some(ended);
        }
    }

    /// `start`, about to be kept, saying the end the book was told of
    /// its hold before it landed, where it was told one. No end is
    /// held on once no start is landing.
    pub(in crate::node::starts) fn ended_early(&mut self, mut start: Kept) -> Kept {
        let early = &mut self.past.ends.early;
        let told = |(hold, _): &(Hold, Ended)| landed(&start) == Some((&hold.0, &hold.1));
        if let Some(at) = early.iter().position(told) {
            let (_, ended) = early.remove(at);
            if takes(&start) {
                start.ended = Some(ended);
            }
        }
        if self.going.is_empty() {
            early.clear();
        }
        if start.refused.is_none() && landed(&start).is_some() {
            self.past.told.tell();
        }
        start
    }
}

impl Starts {
    /// Tells the book that the hold `held` on `machine`, which this
    /// node began, ended as `ended` says. The newest start of that
    /// hold says so from now where it keeps no session and says no
    /// end yet, and the file is told by one line. Where the book
    /// holds no start of the hold and one is still landing, the end
    /// is held for the start that lands as it ([`Book::ended_early`]).
    pub(in crate::node) fn ended(&self, machine: &str, held: &str, ended: Ended) {
        let named = (machine.to_owned(), held.to_owned());
        let mut book = self.lock();
        let Some(start) = book.newest_of(&named) else {
            if !book.going.is_empty() {
                let early = &mut book.past.ends.early;
                if early.len() >= EARLY_MOST {
                    early.remove(0);
                }
                early.push((named, ended));
            }
            return;
        };
        if !takes(start) {
            return;
        }
        start.ended = Some(ended);
        book.past.told.tell();
        self.write_ended(&mut book, named, ended);
    }

    /// Appends a line for the end of `hold` to the book's file, in one
    /// write so it interleaves with no start kept at once. The log is
    /// told of the first the file can't be told, and of how many more
    /// once the file takes one again: holds may end as fast as a
    /// session begins them, and the log is no place for that pace.
    fn write_ended(&self, book: &mut Book, (machine, held): Hold, ended: Ended) {
        let on = EndedOn {
            machine,
            held,
            ended,
        };
        // Words and numbers alone, which are always a line.
        let line = serde_json::to_string(&Line::Ended(on)).unwrap_or_default();
        let line = format!("{line}\n");
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .and_then(|mut file| file.write_all(line.as_bytes()));
        let unwritten = &mut book.past.ends.unwritten;
        match written {
            Ok(()) => {
                let unsaid = std::mem::take(unwritten).saturating_sub(1);
                book.written += line.len() as u64;
                if unsaid > 0 {
                    said!(
                        "{} is told how a hold a start began ended again. Not kept in it, and \
                         not said in the log, since the one that was said: {unsaid}. Each \
                         start keeps its own while this node runs, and the file says them \
                         when it is next written whole",
                        self.file.display()
                    );
                }
            }
            Err(error) => {
                if *unwritten == 0 {
                    said!(
                        "how a hold a start began ended isn't kept in {}: {error}. The start \
                         keeps it while this node runs, and the file says it when it is next \
                         written whole. This is said once until the file is told one again, \
                         and the log then counts those it didn't say",
                        self.file.display()
                    );
                }
                *unwritten = unwritten.saturating_add(1);
            }
        }
    }
}
