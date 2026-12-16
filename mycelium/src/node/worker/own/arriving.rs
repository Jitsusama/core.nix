//! A carried session's arrival, as it presents while the machine it
//! left is still heard to say it.
//!
//! A machine lets a session go as it orders the arrival, and its
//! word of that crosses the links after the start it relayed. An
//! arrival that presents inside those seconds met the presence of
//! the machine it came from: every name it said was that presence's,
//! so each was refused, and the store kept the session as that
//! machine's. The session gave its names up and offered them again
//! a minute on, out of its peers' reach by name until then.
//!
//! Whether a connection is such an arrival is read from what the
//! node keeps, never from what the session says: the hold its
//! process runs in, the command the holder keeps for that hold, and
//! the line the book of starts keeps of it. Whoever asks a start
//! chooses its command, so an arrival's shape alone says nothing of
//! the machine it names: the line must say that machine's node kept
//! the carry ([`crate::node::starts::Kept::arrival`]), which
//! this node keeps only of a relay a link's key proved. Only the
//! presence of the machine that relayed that very start is let go,
//! and only of the session the start names.

use super::super::Present;
use crate::store::{Presence, Store};

impl<S: Store> Present<'_, S> {
    /// `presences` as the store keeps them, less what the machine
    /// this connection's session was carried from is still heard to
    /// say of `session`, which the store lets go of with it: that
    /// machine ordered the arrival the hold `wake` wakes, so it gave
    /// the session up. Any other presence stands as it is read, and
    /// so does that one where the store can't let it go, which the
    /// log then says.
    pub(in super::super) fn arrived(&self, wake: Option<&str>, session: &str) -> Vec<Presence> {
        let mut presences = self.shared.store.presences();
        let from = (presences.iter())
            .find(|one| one.session == session)
            .and_then(|one| one.elsewhere.clone());
        let Some(from) = from.filter(|from| self.relayed_by(wake, session, from)) else {
            return presences;
        };
        if let Err(error) = self.shared.store.remove_presence(session, &from) {
            said!(
                "the arrival of {session} presents while {from}, which relayed its start, \
                 is still heard to say it, and that word couldn't be let go: {error}"
            );
            return presences;
        }
        said!(
            "the arrival of {session} presents while {from}, which relayed its start, is \
             still heard to say it: that word is let go, since the machine gave the \
             session up as it ordered the arrival"
        );
        presences.retain(|one| one.session != session);
        presences
    }

    /// Whether the hold `wake` wakes is the arrival of `session` that
    /// the machine `from` relayed here: the command its holder keeps
    /// is an arrival's, of that session and from that machine, and
    /// the book keeps its start as relayed from there with that
    /// machine's node saying it kept the carry. A relay a line only
    /// names proves nothing, since its asker chose the name, and a
    /// proved relay of a start no carry was kept for is an agent's
    /// own asking there.
    fn relayed_by(&self, wake: Option<&str>, session: &str, from: &str) -> bool {
        let shared = self.shared;
        let Some(wake) = wake else {
            return false;
        };
        let woken = |id: &str| crate::hold::wake(&shared.held, id).to_str() == Some(wake);
        let Some(held) = (crate::hold::held(&shared.held).into_iter()).find(|one| woken(&one.id))
        else {
            return false;
        };
        let arrival = crate::carry::arrives(&held.command)
            .is_some_and(|one| one.session == session && one.from == from);
        arrival
            && (shared.starts.started(&held.id, &shared.machine)).is_some_and(|line| {
                line.relayed_from.as_deref() == Some(from) && line.arrival.said()
            })
    }
}
