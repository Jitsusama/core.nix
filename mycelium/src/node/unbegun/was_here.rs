//! Whether a session was present on this machine since an arrival
//! of it was asked here: the last of the readings a node answers by
//! that an arrival began no session ([`Shared::began_none`]).
//!
//! A session that ran here has its later work here, so a machine
//! that kept anything of one said no, whenever that was kept. But a
//! session that stood here once, left by a carry and is carried
//! back is kept here from that earlier stay: a presence it wrote,
//! its record among the sessions, a line of its leaving among the
//! ends, each for up to a month. Where its arrival then refuses what
//! it was handed and begins none, that no would hold for as long as
//! those are kept, and the session would run on neither machine.
//!
//! So each is read by when the session last said anything here.
//! What it last said before the arrival's start was asked here, as
//! the book of starts keeps that, is of the earlier stay and says
//! nothing of the arrival. What it said at or after that is a
//! session the arrival may have begun, and is a no. A reading that
//! says no time, a time that doesn't read, or an ask that names no
//! hold the book keeps the start of, is a no as before. The start's
//! time is this node's own, kept as it was asked. What a session
//! last said is the session's own word, written on this machine by
//! this machine's clock, so the two are read against each other.

use super::super::Shared;
use crate::store::Store;

/// Whether `at`, when a session last said anything here, is before
/// `asked`, when an arrival's start was asked here: it reads as a
/// time, and that time is earlier. A start whose time isn't known
/// has nothing before it.
fn before(at: Option<&str>, asked: Option<jiff::Timestamp>) -> bool {
    let said = at.and_then(|at| at.parse::<jiff::Timestamp>().ok());
    matches!((said, asked), (Some(said), Some(asked)) if said < asked)
}

impl<S: Store> Shared<S> {
    /// Whether a session of `session` was present on this machine
    /// since the arrival's start in `held` was asked here, or at any
    /// time where the book of starts keeps no such start: a presence
    /// of it stands among this machine's, the record of sessions
    /// holds one here, or the record of sessions that ended for good
    /// or left keeps one, and what that one last said here isn't
    /// from before the start was asked ([`before`]).
    pub(super) fn was_here(&self, session: &str, held: Option<&str>) -> bool {
        let asked = held
            .and_then(|held| self.starts.started(held, &self.machine))
            .and_then(|start| jiff::Timestamp::from_millisecond(start.at).ok());
        self.present_since(session, asked)
    }

    /// Whether a session of `session` was present on this machine
    /// since `asked`, or at any time where that is none, by the
    /// three readings of [`Self::was_here`]: what each keeps of it
    /// last said here isn't from before `asked` ([`before`]).
    pub(in crate::node) fn present_since(
        &self,
        session: &str,
        asked: Option<jiff::Timestamp>,
    ) -> bool {
        let since = |at: Option<&str>| !before(at, asked);
        let present = (self.store.presences().iter())
            .filter(|one| one.elsewhere.is_none() && one.session == session)
            .any(|one| since(one.body.get("at").and_then(serde_json::Value::as_str)));
        let recorded = {
            let inner = self.lock();
            let mut each = inner.state.each_session();
            each.any(|one| one.id == session && one.machine == self.machine && since(Some(&one.at)))
        };
        let ended = (self.ends.last_said(session)).is_some_and(|at| since(Some(&at)));
        present || recorded || ended
    }
}
