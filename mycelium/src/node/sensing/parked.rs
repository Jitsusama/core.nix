//! A cell parked here held by the gathering as it was while it ran
//! ([`Shared::parked_held`]): its senses kept at the fence it was last
//! judged at while its park stands, so a record of its own moving
//! wakes it ([`super::rousing`]).

use std::collections::{BTreeMap, BTreeSet};

use super::super::Shared;
use super::Sensing;
use crate::declared::Kind;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wake::Parked;

impl Sensing {
    /// The fence each cell held as sensing anything was judged at, by
    /// its session: what the last gathering kept of each cell any of
    /// whose senses it took.
    fn fences_held(&self) -> BTreeMap<String, Kind> {
        (self.lock().cells.iter())
            .filter(|(_, cell)| !cell.taken.is_empty())
            .map(|(session, cell)| (session.clone(), cell.fence))
            .collect()
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// `sessions`, with each of this machine's that was sensing at the
    /// last gathering and whose park stands held, and the fence each so
    /// held stands at. A park stands while its marker, written since
    /// the machine started, names a wake file whose holder runs, or
    /// whose host's key a host that runs goes by
    /// ([`super::super::feeding::wakeable`]): the same rule by which
    /// the node wakes one. Where sessions run as an account of their
    /// own, the marker is in that account, where the node doesn't
    /// read, so a park stands too while the node's own mark says it
    /// kept the session's presence for a hold that is parked now and
    /// whose holder runs ([`super::super::worker::parks::kept_parks`]),
    /// the session asked at the address that presence goes by. A
    /// marker is the park's own word, written
    /// before its process ends and cleared by the pi that wakes it, so
    /// a cell is held from then on, whatever its presence still says:
    /// one ended is taken as idle, and one its host is waking, whose
    /// presence names no owner yet, is held as it is. No look tells its
    /// fence while its process is gone or unproved: the one it was last
    /// judged at stands, or the strictest it was seen in, never
    /// loosened, and a look that tells it comes first
    /// ([`Self::cells_judged`]). One that sensed nothing at the last
    /// gathering, as one never seen running here, holds nothing, nor
    /// does one whose park went. Those ended and held are what a record
    /// of their own moving wakes ([`super::rousing::Rousings::hold`]);
    /// one already waking is woken by none.
    pub(super) fn parked_held(
        &self,
        mut sessions: Vec<Session>,
    ) -> (Vec<Session>, BTreeMap<String, Kind>) {
        let mut held = BTreeMap::new();
        let mut ended = BTreeSet::new();
        let judged = self.sensing.fences_held();
        let parked: BTreeSet<String> = (sessions.iter())
            .filter(|session| session.machine == self.machine)
            .filter(|session| judged.contains_key(&session.id))
            .map(|session| session.id.clone())
            .collect();
        if parked.is_empty() {
            self.sensing.rousings.hold(Vec::new(), 0);
            return (sessions, held);
        }
        let (mut parks, _) = super::super::feeding::wakeable(
            (&self.parked, self.boot.began),
            &self.held,
            (&self.hosts, &self.processes),
            |park| parked.contains(&park.session),
        );
        let mut listed = crate::hold::unheld::Listed::default();
        let kept = super::super::worker::parks::kept_parks(&self.held, &mut listed);
        let kept: Vec<Parked> = (kept.into_iter())
            .filter(|(id, _)| parked.contains(id) && !parks.iter().any(|park| &park.session == id))
            .filter_map(|(session, wake)| {
                let address = sessions
                    .iter()
                    .find(|one| one.id == session)?
                    .address
                    .clone();
                Some(Parked {
                    session,
                    addresses: vec![address],
                    wake,
                })
            })
            .collect();
        parks.extend(kept);
        for session in &mut sessions {
            let stands =
                parked.contains(&session.id) && parks.iter().any(|park| park.session == session.id);
            let last = judged.get(&session.id).copied();
            if let (true, Some(last), Ok(seen)) = (stands, last, self.fences.strictest(&session.id))
            {
                if session.state == State::Ended {
                    session.state = State::Idle;
                    ended.insert(session.id.clone());
                }
                held.insert(session.id.clone(), last.max(seen));
            }
        }
        let seq = self.sensing.tray.seq();
        let roused = parks
            .into_iter()
            .filter(|park| ended.contains(&park.session));
        self.sensing.rousings.hold(roused.collect(), seq);
        (sessions, held)
    }
}
