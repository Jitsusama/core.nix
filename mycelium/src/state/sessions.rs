//! How a node's sessions are handed to those that read them: shared,
//! each the very one the node holds, or a copy of each for a reader
//! that changes what it is handed.

use std::sync::Arc;

use super::State;
use crate::record::Session;

#[cfg(test)]
thread_local! {
    /// How many sessions this thread copied whole to hand out.
    pub(crate) static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A copy of `session`, whole, for a reader that changes what it is
/// handed of one it was handed shared ([`State::shared_sessions`]).
#[must_use]
pub fn copied(session: &Session) -> Session {
    #[cfg(test)]
    COPIED.set(COPIED.get() + 1);
    session.clone()
}

/// A session a reader was handed, alone or shared, to change where it
/// lies: one shared is copied as it is first changed, so the one the
/// node holds never is, and one left as it was is copied by nobody.
pub trait Handed {
    /// The session, to read.
    fn read(&self) -> &Session;
    /// The session, to change.
    fn to_change(&mut self) -> &mut Session;
}

impl Handed for Session {
    fn read(&self) -> &Session {
        self
    }

    fn to_change(&mut self) -> &mut Session {
        self
    }
}

impl Handed for Arc<Session> {
    fn read(&self) -> &Session {
        self
    }

    fn to_change(&mut self) -> &mut Session {
        Arc::make_mut(self)
    }
}

impl State {
    /// Every session, by id: a copy of each, which costs the whole of
    /// each at every ask, so only a reader that changes what it is
    /// handed takes them so ([`Self::shared_sessions`]).
    pub fn sessions(&self) -> Vec<Session> {
        self.each_session().map(copied).collect()
    }

    /// Every session, by id, as held.
    pub fn each_session(&self) -> impl Iterator<Item = &Session> {
        self.sessions.values().map(AsRef::as_ref)
    }

    /// Every session, by id, shared, to read once the node is let go:
    /// each the very one held, counted once more, and none copied. One
    /// that moves is held anew, so what is handed out never changes,
    /// and one that stands is the same one at the next ask, which a
    /// keeper knows without reading it.
    #[must_use]
    pub fn shared_sessions(&self) -> Vec<Arc<Session>> {
        self.sessions.values().cloned().collect()
    }
}
