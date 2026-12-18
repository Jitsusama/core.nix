//! Whether a worker's session, as its connection closes, was carried
//! from the hold it ran in.
//!
//! A pi its holder runs itself hands its window to the join of its
//! carried session and leaves by a park woken at once, so its hold
//! lives on and runs no session. The presence that stood for that
//! hold is the node's own, and refused the living word of the
//! machine the session went to, so it is let go where this node's
//! carries say the session was carried from here
//! ([`Present::goes_carried`]).
//!
//! The carries are read with the sight of the session on this
//! machine left out, since the presence that stands is that sight.
//! So a carry reads as on its way for the hour after it was ordered,
//! though its session came back: carried here again, it runs in a
//! hold begun after it left. Read of the session alone, that carry
//! let go a session that parked in the hold it came back in, as its
//! connection closed before its holder wrote the park: no mark was
//! made for the parked hold, the node listed the session no more, and
//! no line woke it. A carry is therefore read of the hold too: one
//! ordered before a hold began is one its session came back from, as
//! it is where a hold's line is kept ([`crate::node::comes_back`]),
//! and takes no session from that hold ([`Shared::took_from`]).
//!
//! KNOWN: a session's last word, as it says an end
//! ([`super::restarts`]), is still read of the session alone, so one
//! back from a carry that ends within the hour keeps no last word.

use crate::carry::kept;
use crate::store::Store;

use super::super::Shared;
use super::Present;
use super::stands::Paced;

/// The carries this node kept by which a session's end here is a
/// carry, as one look reads them ([`Shared::carried_past_close`]).
#[derive(Default)]
pub(super) struct Away(Vec<kept::Kept>);

impl Away {
    /// Those of them that took `session`.
    fn of<'a>(&'a self, session: &'a str) -> impl Iterator<Item = &'a kept::Kept> {
        let its = move |carry: &&kept::Kept| carry.said("session") == session;
        self.0.iter().filter(its)
    }

    /// Whether one of them took `session`, from whatever hold.
    pub(super) fn took(&self, session: &str) -> bool {
        self.of(session).next().is_some()
    }
}

impl<S: Store> Shared<S> {
    /// The carries by which a session's end here is a carry, as
    /// [`Self::carried_away`] judges one, but for one sight: where a
    /// session is seen on this machine is left out. It is asked of a
    /// worker's presence that stands past its connection's close
    /// ([`super::stands`]), and that presence is the sight: it is
    /// the node's own, so it lives while the node does, and from the
    /// moment its session's done file says it left, a carry whose
    /// session is seen here reads as back, for as long as the
    /// presence stood. A sight of it on another machine counts as
    /// before. None where the carries can't be read, so what stands
    /// then stands as it did. What it gives: a session that was
    /// carried is not kept present here by the hold that keeps its
    /// window, so the machine it went to is believed.
    pub(super) fn carried_past_close(&self) -> Away {
        let seen = self.carried_seen(|machine| machine != self.machine);
        Away(seen.unwrap_or_default())
    }

    /// Whether one of `away` took `session` from the hold `wake`
    /// wakes: it was ordered since that hold began. One ordered
    /// before took the session from another hold, and the session
    /// came back in this one. Both times are this machine's clock's:
    /// the node's as it kept the carry, and the holder's as the hold
    /// began. Where the hold names no beginning that reads, or
    /// `wake` names no hold, every carry of the session counts, as
    /// each did before a hold was asked after: a presence let go is
    /// said again by the program that presents, and one that stands
    /// for a session carried away refuses the machine it went to.
    fn took_from(&self, away: &Away, session: &str, wake: Option<&str>) -> bool {
        let began = wake.and_then(|wake| self.hold_began(wake));
        away.of(session)
            .any(|carry| began.is_none_or(|began| carry.at >= began))
    }

    /// When the hold `wake` wakes began, as its holder's record says;
    /// none where no hold kept here has that wake file, or its
    /// record names no time that reads.
    fn hold_began(&self, wake: &str) -> Option<jiff::Timestamp> {
        let woken = |id: &str| crate::hold::wake(&self.held, id).to_str() == Some(wake);
        let mut holds = crate::hold::held(&self.held).into_iter();
        holds.find(|one| woken(&one.id))?.since.parse().ok()
    }
}

impl<S: Store> Present<'_, S> {
    /// Lets go what this connection holds where the hold it ran in
    /// lives and this node's carries say its session was carried
    /// from that hold ([`Shared::took_from`]), read once a look into
    /// `away`; whether it did. A pi its holder runs itself hands its
    /// window to the join of its carried session and leaves by a
    /// park woken at once, so its hold lives on running no session,
    /// and the presence that stood for it refused the living word of
    /// the machine the session went to. A session whose program starts
    /// again in place while its carry is in flight goes so too, and
    /// is present again as it presents. What it gives: a carried
    /// session is read where it runs, and one that came back stands
    /// in the hold it came back in.
    pub(super) fn goes_carried(&self, away: &mut Option<Away>) -> bool {
        let Some(session) = self.holdings.of(self.id).map(|holding| holding.session) else {
            return false;
        };
        let away = away.get_or_insert_with(|| self.shared.carried_past_close());
        let wake = (self.holdings.lock().connections.get(&self.id))
            .and_then(|connection| connection.wake.clone());
        if !self.shared.took_from(away, &session, wake.as_deref()) {
            return false;
        }
        self.let_go();
        let line = format!(
            "a worker's presence of {session} is let go as its connection closes, though \
             the hold it ran in lives: this node's carries say it was carried from here"
        );
        self.holdings.say_paced(Paced::Carried, &session, &line);
        true
    }
}
