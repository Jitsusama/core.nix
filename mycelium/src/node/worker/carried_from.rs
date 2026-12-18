//! Whether a worker's session, as the node lets go of it, was carried
//! from the hold it ran in.
//!
//! A pi its holder runs itself hands its window to the join of its
//! carried session and leaves by a park woken at once, so its hold
//! lives on and runs no session. The presence that stood for that
//! hold is the node's own, and refused the living word of the
//! machine the session went to, so it is let go where this node's
//! carries say the session was carried from here
//! ([`Present::goes_carried`]). And a session told to carry says its
//! end as it leaves: that end is its carry's close, and stands for
//! no last word ([`super::restarts`]).
//!
//! The carries are read with the sight of the session on this
//! machine left out, since the presence that stands is that sight.
//! So a carry reads as on its way for the hour after it was ordered,
//! though its session came back: carried here again, it runs in a
//! hold begun after it left. Read of the session alone, such a carry
//! would let go a session that parks in the hold it came back in, as
//! its connection closes before its holder writes the park: no mark
//! would be made for the parked hold, the node would list the
//! session no more, and no line would wake it. And it would take the
//! end of a session that ends in that hold for a carry's close, so
//! no machine would hear what the session last said. A carry is
//! therefore read of the hold too: one ordered before a hold began
//! is one its session came back from, as it is where a hold's line
//! is kept ([`crate::node::comes_back`]), and takes no session from
//! that hold ([`Away::took`]).
//!
//! When a hold began is its holder's record's to say, and that
//! record goes with the hold: the look that lets a session's
//! presence go for good is the one that finds its hold ended, and
//! reads no record of it. So the beginning is read as the session
//! presents, while its process runs in the hold, and kept on its
//! connection ([`Present::presents_in`]). A connection that keeps
//! none, as one the node stood again as it started, is read by the
//! record of the hold it names as it is asked
//! ([`Present::began_in`]).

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
    /// Whether one of them took `session` from a hold that began at
    /// `began`: it was ordered since then. One ordered before took
    /// the session from another hold, and the session came back in
    /// this one. Both times are this machine's clock's: the node's
    /// as it kept the carry, and the holder's as the hold began.
    /// Where no beginning is known, every carry of the session
    /// counts, as each did before a hold was asked after: a
    /// presence let go is said again by the program that presents,
    /// and one that stands for a session carried away refuses the
    /// machine it went to.
    pub(super) fn took(&self, session: &str, began: Option<jiff::Timestamp>) -> bool {
        let its = |carry: &&kept::Kept| carry.said("session") == session;
        let mut carries = self.0.iter().filter(its);
        carries.any(|carry| began.is_none_or(|began| carry.at >= began))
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
    /// Keeps on this connection that its process presents in the
    /// hold `wake` wakes, or in none, and when that hold began
    /// ([`Shared::hold_began`]). The beginning is read once a hold:
    /// a holder writes it as the hold begins, and never again. One
    /// read stands while the connection names that hold or none, so
    /// an end said as the hold goes is judged by the hold its
    /// session ran in; it is forgotten where the connection names
    /// another hold, whose own is read.
    pub(super) fn presents_in(&self, wake: Option<&str>) {
        let known = (self.holdings.lock().connections.get(&self.id))
            .is_some_and(|ours| ours.began.is_some() && ours.wake.as_deref() == wake);
        let read = wake
            .filter(|_| !known)
            .and_then(|wake| self.shared.hold_began(wake));
        if let Some(ours) = self.holdings.lock().connections.get_mut(&self.id) {
            let same = wake.is_none() || ours.wake.as_deref() == wake;
            ours.began = read.or(ours.began.filter(|_| same));
            ours.wake = wake.map(str::to_owned);
        }
    }

    /// When the hold this connection's process ran in began: as kept
    /// while it presented there ([`Self::presents_in`]), else as the
    /// record of the hold the connection names says now. None where
    /// neither says, so every carry of its session counts
    /// ([`Away::took`]).
    pub(super) fn began_in(&self) -> Option<jiff::Timestamp> {
        let (began, wake) = (self.holdings.lock().connections.get(&self.id))
            .map(|ours| (ours.began, ours.wake.clone()))?;
        began.or_else(|| self.shared.hold_began(wake.as_deref()?))
    }

    /// Lets go what this connection holds where the hold it ran in
    /// lives and this node's carries say its session was carried
    /// from that hold ([`Away::took`]), read once a look into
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
        if !away.took(&session, self.began_in()) {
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
