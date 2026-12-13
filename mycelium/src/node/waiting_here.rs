//! The sessions of this machine waiting on work of their own: read
//! from the leases its store holds and from the notes the harness
//! keeps of the jobs each session has out.

use std::collections::HashSet;

use super::{Shared, idle};
use crate::place;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The sessions of this machine waiting on work of their own at `now`,
    /// by id: each holding a background command's lease, and each of
    /// `sessions`, the node's book, that runs here and whose pi the
    /// harness notes jobs out for, as a wait, a fleet or a round. One
    /// note is sought for each such session and no other file of the
    /// notes' folder is opened ([`idle::with_jobs`]), and a session
    /// elsewhere reads no note here. The log says each note unread as
    /// a read first finds it so ([`idle::Unreads`]), or nothing would
    /// show why a lane is never told idle nor ended.
    pub(super) fn waiting_here(
        &self,
        now: jiff::Timestamp,
        sessions: &[Session],
    ) -> HashSet<String> {
        self.waiting_among(now, &self.ids_here(sessions))
    }

    /// The ids of those of `sessions` that run on this machine.
    fn ids_here(&self, sessions: &[Session]) -> Vec<String> {
        let here = |session: &&Session| session.machine == self.machine;
        let id = |session: &Session| session.id.clone();
        sessions.iter().filter(here).map(id).collect()
    }

    /// What [`Self::waiting_here`] answers of the sessions `here`,
    /// each by its id.
    fn waiting_among(&self, now: jiff::Timestamp, here: &[String]) -> HashSet<String> {
        let mut waiting = idle::waiting(&self.store.holdings(), now);
        // The harness notes each session's jobs in its own folder: the
        // one the node was told, or the one its steer inboxes lie in.
        let running = place::jobs(self.runs.trees.told.as_deref(), &self.steers);
        let mut unread = Vec::new();
        let here = here.iter().map(String::as_str);
        waiting.extend(idle::with_jobs(&running, here, idle::pi_runs, &mut unread));
        for line in self.notes_unread.newly(&running, &unread) {
            said!("{line}");
        }
        waiting
    }

    /// What [`Self::waiting_here`] answers at `now`, read apart from
    /// the node's one thread, since the leases and the harness's notes
    /// are files; none where that reading stopped. Each asking reads
    /// for itself and waits for as long as the disk takes.
    pub(super) async fn waiting_here_apart(
        &self,
        now: jiff::Timestamp,
        sessions: &[Session],
    ) -> Option<HashSet<String>> {
        let (shared, here) = (self.clone(), self.ids_here(sessions));
        let read = tokio::task::spawn_blocking(move || shared.waiting_among(now, &here));
        read.await.ok()
    }
}
