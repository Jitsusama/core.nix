//! How a worker's node takes the lines it read among those its store holds
//! ([`super`]): which of them it keeps to judge against its sessions, and
//! when each is held to have reached its machine.

use tokio::time::Instant;

use super::super::super::Shared;
use super::{AHEAD_MOST, Landed, READ_FOR, SENT_BEFORE, held};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Takes `landed`, the lines the node read among those its
    /// store holds, away from its own thread. As it starts, only
    /// those sent no more than [`SENT_BEFORE`] before the floor,
    /// since the node before judged every older one that had landed,
    /// and no more than [`AHEAD_MOST`] after now, since one stamped
    /// further ahead would pass that floor at every start for good.
    /// Where no node before left a floor, none of the first it reads
    /// is taken: a store holds every line its machine ever took, and
    /// nothing says which of them a node of a build before this one
    /// settled. Read again after its watch lost some, each is one
    /// that landed while this node ran and no node judged, so all
    /// are taken, whenever they were sent.
    ///
    /// `listed` is this node's clock as it listed the store for
    /// this read, in milliseconds, and says when each reached this
    /// machine ([`Landed::reached`]). One held as the node started was here
    /// when its id says, as far as this node can say, and before that
    /// listing and before every line the node saw land, since the store
    /// held it before the node watched: a read takes minutes on a full
    /// store, lines land throughout, and none stamped ahead may outlast one
    /// of those. One a later read finds reached it at that listing,
    /// whatever its id says: it landed while this node ran, after all the
    /// node held then.
    pub(in crate::node) fn rouse_read(&self, mut landed: Vec<Landed>, listed: i64) {
        if !self.starts_apart {
            return;
        }
        {
            let mut kept = held(&self.rousing.kept);
            let mut queued = held(&self.rousing.landed);
            if std::mem::replace(&mut kept.read, true) {
                for line in &mut landed {
                    line.reached = listed;
                }
            } else {
                let live = kept.pending.iter().chain(queued.iter());
                let live = live.map(|line| line.reached).min();
                let before = live.map_or(listed, |live| listed.min(live.saturating_sub(1)));
                for line in &mut landed {
                    line.reached = line.sent.min(before);
                }
                // A session that ran across this node's start may have
                // presented while these lines were read, and none of them
                // was judged against it before now: each is, from here, as
                // against one yet to.
                kept.early_until = Some(Instant::now() + READ_FOR);
                let from = kept.record(&self.held).floor;
                kept.started_from = Some(from);
                let record = kept.record(&self.held);
                let since = record.floor.saturating_sub(SENT_BEFORE);
                let (first, read) = (std::mem::take(&mut record.first), landed.len());
                landed.retain(|line| !first && line.sent >= since);
                if first && read > 0 {
                    said!(
                        "no node before this one left what it settled beside its holds, so \
                         this one wakes no seat for the {read} lines its store held as it \
                         started"
                    );
                }
                let sent = landed.len();
                landed.retain(|line| line.sent <= listed.saturating_add(AHEAD_MOST));
                if landed.len() < sent {
                    said!(
                        "{} lines the store held as this node started say they were sent \
                         more than a minute after now, so it wakes no seat for them",
                        sent - landed.len()
                    );
                }
            }
            queued.extend(landed);
        }
        self.look_apart();
    }
}
