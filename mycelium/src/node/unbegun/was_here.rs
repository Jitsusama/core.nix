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
//! says no time, a time that doesn't read, or an ask the book keeps
//! no such time for, is a no as before. The start's time is this
//! node's own, kept as it was asked. What a session last said is
//! the session's own word, written on this machine by this
//! machine's clock, so the two are read against each other.
//!
//! The book keeps that time two ways ([`Shared::arrival_asked`]).
//! An ask that names the hold its start was answered with is read
//! by that start's own line. An ask that names none is of a start
//! that was never answered, as where this node ended between
//! asking the holder and keeping the line: it is read by the word
//! the book laid as it made the id of the arrival's hold, the
//! newest of that session relayed by the machine that asks, which
//! names the hold as well. The asker's own time is never read: it
//! is another clock's, and a clock set back there would call a
//! session the arrival began an earlier stay.

use super::super::Shared;
use crate::store::Store;

/// What this node's book of starts keeps of the arrival an ask is
/// after ([`Shared::arrival_asked`]).
#[derive(Debug)]
pub(super) struct Asked {
    /// The hold its start began in here: the one the ask names,
    /// else the one whose id this node made for it.
    pub(super) held: Option<String>,
    /// When its start was asked here, by this machine's clock.
    pub(super) at: Option<jiff::Timestamp>,
}

/// Whether `at`, when a session last said anything here, is before
/// `asked`, when an arrival's start was asked here: it reads as a
/// time, and that time is earlier. A start whose time isn't known
/// has nothing before it.
fn before(at: Option<&str>, asked: Option<jiff::Timestamp>) -> bool {
    let said = at.and_then(|at| at.parse::<jiff::Timestamp>().ok());
    matches!((said, asked), (Some(said), Some(asked)) if said < asked)
}

impl<S: Store> Shared<S> {
    /// The hold the arrival of `session` began in here and when its
    /// start was asked here, as this node's book of starts keeps
    /// them for the machine `from`, whose carry asked it. Where the
    /// ask names `held`, that hold and the time of its start's line.
    /// Where it names none, the hold and the time of the word the
    /// book laid as it made the id of the hold of that session's
    /// newest arrival relayed by `from`
    /// ([`crate::node::starts::Starts::arriving`]). A word dated
    /// after this ask, as a clock set back since leaves one, names
    /// its hold and no time: everything the session ever said here
    /// would read as from before it.
    pub(super) fn arrival_asked(&self, session: &str, held: Option<&str>, from: &str) -> Asked {
        let time = |at: i64| jiff::Timestamp::from_millisecond(at).ok();
        if let Some(held) = held {
            let start = self.starts.started(held, &self.machine);
            return Asked {
                held: Some(held.to_owned()),
                at: start.and_then(|start| time(start.at)),
            };
        }
        let now = jiff::Timestamp::now();
        let laid = self.starts.arriving(session, from, &self.machine);
        Asked {
            at: (laid.as_ref())
                .and_then(|(_, at)| time(*at))
                .filter(|at| *at <= now),
            held: laid.map(|(held, _)| held),
        }
    }

    /// Whether a session of `session` was present on this machine
    /// since `asked`, when the arrival's start was asked here, or at
    /// any time where that is none: a presence of it stands among
    /// this machine's, the record of sessions holds one here, or the
    /// record of sessions that ended for good or left keeps one, and
    /// what that one last said here isn't from before `asked`
    /// ([`before`]).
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
