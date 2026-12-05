//! A worker's session standing through its program's start-again. A
//! hold outlives the program it runs and starts it again in place: the
//! new program is the same session, on a new connection. Were its
//! presence and its leases let go as the old connection closed, every
//! peer would read the session as gone and its files as free until it
//! came back. So where the closing connection's process ran in a hold
//! this node still keeps, what it held stands: until a process in that
//! hold presents, when the same session takes it over as it stands and
//! another ends it, or until the hold ends or parks, since a parked
//! hold runs no program to start again. No timer lets it go, and a
//! session in no hold is let go as its connection closes.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::super::Shared;
use super::{Holdings, Present};
use crate::store::Store;

/// The wake files of the holds kept in `held` whose holders run and
/// which aren't parked, as each names its hold to a presence
/// ([`super::own::wake_of`]): those that may start a program again.
fn living(held: &Path) -> HashSet<String> {
    crate::hold::held(held)
        .iter()
        .filter(|one| !one.parked)
        .filter_map(|one| crate::hold::wake(held, &one.id).to_str().map(str::to_owned))
        .collect()
}

impl Holdings {
    /// Lets go each session that stands whose hold has ended or
    /// parked, as what is held here changes and each minute after,
    /// since a holder that ended without letting its hold go says
    /// nothing. Nothing is read where none stands, and a held folder
    /// that can't be read ends nothing, since every hold would read as
    /// gone.
    pub(in crate::node) fn let_go_ended<S: Store>(&self, shared: &Shared<S>) {
        let standing: Vec<(u64, i32, Option<String>)> = (self.lock().connections.iter())
            .filter(|(_, connection)| connection.stands)
            .map(|(id, connection)| (*id, connection.pid, connection.wake.clone()))
            .collect();
        if standing.is_empty() || fs::read_dir(&shared.held).is_err() {
            return;
        }
        let living = living(&shared.held);
        for (id, pid, wake) in standing {
            if wake.is_some_and(|wake| living.contains(&wake)) {
                continue;
            }
            let stood = Present {
                shared,
                holdings: self,
                id,
                pid,
                started: None,
            };
            if let Some(session) = stood.let_go() {
                said!(
                    "a worker's presence of {session}, which stood since its connection \
                     closed, is let go: the hold it ran in has ended or parked"
                );
            }
        }
    }
}

impl<S: Store> Present<'_, S> {
    /// Lets go what this connection holds, its leases before its
    /// presence, and closes it; the session it held, if any.
    pub(super) fn let_go(&self) -> Option<String> {
        if let Some(holding) = self.holdings.of(self.id) {
            self.unlease(&holding.session);
        }
        let holding = self.holdings.close(self.id)?;
        if let Err(error) = self.shared.store.remove_own_presence(&holding.session) {
            said!(
                "a worker's presence of {} couldn't be let go: {error}",
                holding.session
            );
        }
        Some(holding.session)
    }

    /// What becomes of what this connection holds as it closes: it
    /// stands where the hold its process ran in, as its last presence
    /// was told, still lives unparked, and is let go otherwise. The hold is the
    /// one found while the process ran, since a process that has ended
    /// is in none. And it stands only where no other connection from
    /// that hold holds a session still: a program its hold's session
    /// started, present as a session of its own, is no program the
    /// hold starts again, so beside a living one it is let go.
    pub(super) fn leave(&self) {
        let held_in = {
            let held = self.holdings.lock();
            let wake = (held.connections.get(&self.id))
                .filter(|connection| connection.holding.is_some())
                .and_then(|connection| connection.wake.clone());
            let beside = held.connections.iter().any(|(id, other)| {
                *id != self.id && !other.stands && other.holding.is_some() && other.wake == wake
            });
            wake.filter(|_| !beside)
        };
        if held_in.is_some_and(|wake| living(&self.shared.held).contains(&wake))
            && let Some(connection) = self.holdings.lock().connections.get_mut(&self.id)
            && let Some(holding) = &connection.holding
        {
            said!(
                "a worker's presence of {} stands past its connection's close, while the \
                 hold it ran in lives",
                holding.session
            );
            connection.stands = true;
            return;
        }
        self.let_go();
    }

    /// Settles what stands for the hold `wake` names, as this
    /// connection, whose process runs in it, presents `session`. One
    /// that stands as `session` is taken over as it stands, its leases
    /// with it, where this connection holds nothing yet, so the
    /// presence is judged as one said again and the leases read as
    /// they did until the session says its own. Any other has ended,
    /// since the hold's program is another session now, and is let go.
    /// What stands for another hold is left.
    pub(super) fn take_over(&self, wake: Option<&str>, session: &str) {
        let ended = {
            let mut held = self.holdings.lock();
            let connections = &mut held.connections;
            if let Some(ours) = connections.get_mut(&self.id) {
                ours.wake = wake.map(str::to_owned);
            }
            let free = (connections.get(&self.id)).is_some_and(|ours| ours.holding.is_none());
            let stood: Vec<(u64, i32, bool)> = (connections.iter())
                .filter(|(_, other)| {
                    other.stands && wake.is_some() && other.wake.as_deref() == wake
                })
                .map(|(id, other)| {
                    let same = (other.holding.as_ref()).is_some_and(|its| its.session == session);
                    (*id, other.pid, same && free)
                })
                .collect();
            let mut ended = Vec::new();
            for (id, pid, taken) in stood {
                if !taken {
                    ended.push((id, pid));
                } else if let Some(was) = connections.remove(&id)
                    && let Some(ours) = connections.get_mut(&self.id)
                {
                    ours.holding = was.holding;
                    ours.leased = was.leased;
                }
            }
            ended
        };
        for (id, pid) in ended {
            let stood = Present {
                shared: self.shared,
                holdings: self.holdings,
                id,
                pid,
                started: None,
            };
            if let Some(was) = stood.let_go() {
                said!(
                    "a worker's presence of {was}, which stood since its connection closed, \
                     is let go: {session} presents in the hold it ran in"
                );
            }
        }
    }
}
