//! The line a list of the sessions writes of each session, kept while
//! the session stands. A list is asked over and over, by every
//! session's harness and the person's views, and each answer wrote
//! every session the node holds as JSON anew, though a session that
//! stands is the very one it was at the ask before
//! ([`crate::state::State::shared_sessions`]). A line is read only
//! for the very session it was written of and goes with it, so what
//! is kept is a line for each session the last list said: some four
//! thousand bytes each, two million for five hundred.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use crate::record::Session;

/// How the line that answers a list of the sessions opens, as
/// [`crate::wire::Answer`] writes a
/// [`crate::wire::Response::Sessions`] that is done.
const OPENS: &[u8] = br#"{"Ok":{"Sessions":["#;

/// How that line closes, its end with it.
const CLOSES: &[u8] = b"]}}\n";

#[cfg(test)]
thread_local! {
    /// How many sessions this thread wrote as JSON for a list, for
    /// the cases that hold a list to writing only what moved.
    pub(in crate::node) static WRITTEN: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
    /// How many lines the last list this thread wrote left kept, for
    /// the cases that hold a line to going with its session.
    pub(in crate::node) static KEPT: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// `session` as JSON, as a list says it.
fn written(session: &Session, line: &mut Vec<u8>) -> io::Result<()> {
    #[cfg(test)]
    WRITTEN.set(WRITTEN.get() + 1);
    serde_json::to_writer(line, session).map_err(io::Error::other)
}

/// A session and the line written of it.
struct Line {
    /// The session it was written of: the line is that one's alone.
    of: Arc<Session>,
    /// That session as JSON.
    bytes: Box<[u8]>,
}

/// What is kept between two lists.
#[derive(Default)]
struct Kept {
    /// The line of each session the last list said from one, by
    /// where that session is held: nothing else is held there while
    /// the line holds it.
    lines: HashMap<usize, Line>,
    /// How long the last list's line was, which the next is near.
    long: usize,
}

/// The line of each session a list of the sessions said, kept for the
/// next list while that session stands.
#[derive(Default)]
pub(in crate::node) struct Written(Mutex<Kept>);

impl Written {
    /// The line that answers a list of `held`, the sessions the node
    /// holds, in their order: each written as JSON, as the answer
    /// written whole says them, byte for byte. One of `laid`, which
    /// names its place among `held` in that order, is written anew
    /// as the copy given says it. Every other is written from the
    /// line kept of it where it is the very session that line was
    /// written of, and anew where it is not; the lines of sessions
    /// that are held no more are let go.
    ///
    /// # Errors
    ///
    /// When a session can't be written as JSON.
    pub(in crate::node) fn line(
        &self,
        held: &[Arc<Session>],
        laid: &[(usize, Session)],
    ) -> io::Result<Vec<u8>> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut stand = HashMap::with_capacity(held.len());
        let mut line = Vec::with_capacity(kept.long);
        line.extend_from_slice(OPENS);
        let mut laid = laid.iter().peekable();
        for (place, one) in held.iter().enumerate() {
            if place > 0 {
                line.push(b',');
            }
            if let Some((_, copy)) = laid.next_if(|(at, _)| *at == place) {
                written(copy, &mut line)?;
                continue;
            }
            let at = Arc::as_ptr(one).addr();
            let said = match kept.lines.remove(&at) {
                Some(said) if Arc::ptr_eq(&said.of, one) => said,
                _ => {
                    let mut bytes = Vec::new();
                    written(one, &mut bytes)?;
                    Line {
                        of: Arc::clone(one),
                        bytes: bytes.into(),
                    }
                }
            };
            line.extend_from_slice(&said.bytes);
            stand.insert(at, said);
        }
        line.extend_from_slice(CLOSES);
        #[cfg(test)]
        KEPT.set(stand.len());
        kept.lines = stand;
        kept.long = line.len();
        Ok(line)
    }
}
