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
//! session in no hold is let go as its connection closes. Nor does
//! one stand whose hold was asked to end, which starts nothing again.
//!
//! A program below a hold decides how often it connects, presents and
//! hangs up, so what the log says of a presence that stands or is let
//! go is said once a minute a node, the rest by their count
//! ([`Holdings::say_stood`]).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::super::Shared;
use super::watch::Leaving;
use super::{Holdings, Present};
use crate::store::Store;

/// The wake files of the holds kept in `held` whose holders run and
/// which aren't parked or asked to end, as each names its hold to a
/// presence ([`super::own::wake_of`]): those that may start a program
/// again.
fn living(held: &Path) -> HashSet<String> {
    crate::hold::held(held)
        .iter()
        .filter(|one| !one.parked && !ending(held, one))
        .filter_map(|one| crate::hold::wake(held, &one.id).to_str().map(str::to_owned))
        .collect()
}

/// Whether an end was asked of the hold `one` kept in `held`: its
/// mark is written before its program is told, and names that program,
/// so the program's hang-up, which comes before its holder takes the
/// record away, finds it. A mark naming another run was left from it,
/// and says nothing of this one.
fn ending(held: &Path, one: &crate::hold::Held) -> bool {
    crate::hold::read_small(&crate::hold::ending(held, &one.id))
        .is_some_and(|said| said.trim().parse() == Ok(one.pid))
}

impl Holdings {
    /// Says in the log `what` of a worker's presence of `session`,
    /// which is that it stands or is let go: once a minute a node,
    /// whatever the sessions, and those that went unsaid by their
    /// count and the last of their sessions once that minute is over,
    /// as a watch that left is said ([`super::watch::Left`]).
    fn say_stood(&self, session: &str, what: &str) {
        let now = tokio::time::Instant::now();
        let leaving = self.lock().stood_said.says(now, session);
        match leaving {
            Leaving::Said(0) => said!("a worker's presence of {session}{what}"),
            Leaving::Said(unsaid) => said!(
                "a worker's presence of {session}{what}; {unsaid} more of this node's \
                 workers' presences stood or were let go since that was last said"
            ),
            Leaving::Later(over) => {
                let holdings = self.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(over).await;
                    let now = tokio::time::Instant::now();
                    let unsaid = holdings.lock().stood_said.over(now);
                    if let Some((unsaid, last)) = unsaid {
                        said!(
                            "{unsaid} more of this node's workers' presences stood or were \
                             let go in the minute now over, the last of {last}"
                        );
                    }
                });
            }
            Leaving::Counted => {}
        }
    }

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
                let what = ", which stood since its connection closed, is let go: the hold \
                            it ran in has ended or parked";
                self.say_stood(&session, what);
            }
        }
    }
}

impl<S: Store> Present<'_, S> {
    /// The wake file of the hold this connection's process runs in, if
    /// it runs in one ([`super::own::wake_of`]), and none where the
    /// process that connected is shown to have started at another time
    /// than the one now holding its number: a process that took the
    /// number since is no end of this connection, so the hold it runs
    /// in is none of the connection's to stand for, take over or end.
    pub(super) fn hold(&self) -> Option<String> {
        let shared = self.shared;
        let now = super::super::started_at(Some(self.pid), &shared.processes);
        if self.started.is_some() && now != self.started {
            return None;
        }
        super::own::wake_of(&shared.held, self.pid, &shared.processes)
    }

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
    /// was told, still lives, neither parked nor asked to end, and is
    /// let go otherwise. The hold is the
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
        let stood = held_in
            .filter(|wake| living(&self.shared.held).contains(wake))
            .and_then(|_| {
                let mut held = self.holdings.lock();
                let connection = held.connections.get_mut(&self.id)?;
                let session = connection.holding.as_ref()?.session.clone();
                connection.stands = true;
                Some(session)
            });
        let Some(session) = stood else {
            self.let_go();
            return;
        };
        let what = " stands past its connection's close, while the hold it ran in lives";
        self.holdings.say_stood(&session, what);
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
                let what = format!(
                    ", which stood since its connection closed, is let go: {session} presents \
                     in the hold it ran in"
                );
                self.holdings.say_stood(&was, &what);
            }
        }
    }
}
