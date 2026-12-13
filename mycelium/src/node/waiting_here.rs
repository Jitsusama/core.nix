//! The sessions of this machine waiting on work of their own: read
//! from the leases its store holds and from the notes the harness
//! keeps of the jobs each session has out.

use std::collections::HashSet;

use super::{Shared, idle};
use crate::place;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The sessions of this machine waiting on work of their own at `now`,
    /// by id: each holding a background command's lease, or whose pi the
    /// harness notes jobs out for, as a wait, a fleet or a round. None
    /// where the notes' folder is there but can't be read, since then any
    /// session may be at work. The log says each note unread, and such a
    /// folder, as a read first finds it so ([`idle::Unreads`]), or
    /// nothing would show why a lane is never told idle nor ended.
    pub(super) fn waiting_here(&self, now: jiff::Timestamp) -> Option<HashSet<String>> {
        let mut waiting = idle::waiting(&self.store.holdings(), now);
        // The harness notes each session's jobs in its own folder: the
        // one the node was told, or the one its steer inboxes lie in.
        let running = place::jobs(self.runs.trees.told.as_deref(), &self.steers);
        let mut unread = Vec::new();
        let noted = idle::with_jobs(&running, idle::pi_runs, &mut unread);
        // Said before the read answers, since a folder unlisted is none.
        for line in self.notes_unread.newly(&running, &unread) {
            said!("{line}");
        }
        waiting.extend(noted?);
        Some(waiting)
    }

    /// What [`Self::waiting_here`] answers at `now`, read apart from
    /// the node's one thread, since the leases and the harness's notes
    /// are files; none where that reading stopped, as where the notes
    /// can't be read. Each asking reads for itself and waits for as
    /// long as the disk takes.
    pub(super) async fn waiting_here_apart(&self, now: jiff::Timestamp) -> Option<HashSet<String>> {
        let shared = self.clone();
        let read = tokio::task::spawn_blocking(move || shared.waiting_here(now));
        read.await.ok().flatten()
    }
}
