//! The node's own asks of its turns: a holder's ask for one, and the
//! look a waiting holder makes at them.

use super::Asked;
use crate::node::Shared;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Asks a turn for the holder resuming `session`, as the sessions
    /// stand now.
    pub(in crate::node) fn ask_turn(&self, session: &str) -> Asked {
        let mut inner = self.lock();
        let sessions = inner.state.sessions();
        inner
            .turns
            .ask(session, &sessions, tokio::time::Instant::now())
    }

    /// Ends the turns their sessions are done with and lets the next
    /// through, at most once each [`super::LOOKS_EVERY`] however many
    /// holders wait, since each look reads every session record.
    pub(in crate::node) fn pass_turns(&self) {
        let now = tokio::time::Instant::now();
        let mut inner = self.lock();
        if !inner.turns.due(now) {
            return;
        }
        let sessions = inner.state.sessions();
        inner.turns.pass(&sessions, now);
    }
}
