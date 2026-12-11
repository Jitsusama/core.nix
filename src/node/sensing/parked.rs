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
    /// `sessions`, each ended here with its park standing taken as
    /// idle while the cell was sensing at the last gathering, with
    /// the fence each so taken stands at. A park stands while its
    /// marker, written since the machine started, names a wake file
    /// whose holder runs, or whose host's key a host that runs goes
    /// by ([`super::super::feeding::wakeable`]): the same rule by which the
    /// node wakes one. A marker is the park's own word, written
    /// before its process ends, so a cell is held from then on,
    /// whatever its presence still says. Its process is gone, so no
    /// look tells its fence: the one it was last judged at stands,
    /// or the strictest it was seen in, never loosened. One that
    /// sensed nothing at the last gathering, as one never seen
    /// running here, holds nothing, nor does one whose park went.
    /// Those held are what a record of their own moving wakes
    /// ([`super::rousing::Rousings::hold`]).
    pub(super) fn parked_held(
        &self,
        mut sessions: Vec<Session>,
    ) -> (Vec<Session>, BTreeMap<String, Kind>) {
        let mut held = BTreeMap::new();
        let judged = self.sensing.fences_held();
        let parked: BTreeSet<String> = (sessions.iter())
            .filter(|session| session.machine == self.machine && session.state == State::Ended)
            .filter(|session| judged.contains_key(&session.id))
            .map(|session| session.id.clone())
            .collect();
        if parked.is_empty() {
            self.sensing.rousings.hold(Vec::new(), 0);
            return (sessions, held);
        }
        let (parks, _) = super::super::feeding::wakeable(
            (&self.parked, self.boot.began),
            &self.held,
            (&self.hosts, &self.processes),
            |park| parked.contains(&park.session),
        );
        for session in &mut sessions {
            let stands =
                parked.contains(&session.id) && parks.iter().any(|park| park.session == session.id);
            let last = judged.get(&session.id).copied();
            if let (true, Some(last), Ok(seen)) = (stands, last, self.fences.strictest(&session.id))
            {
                session.state = State::Idle;
                held.insert(session.id.clone(), last.max(seen));
            }
        }
        let seq = self.sensing.tray.seq();
        let roused = parks
            .into_iter()
            .filter(|park| held.contains_key(&park.session));
        self.sensing.rousings.hold(roused.collect(), seq);
        (sessions, held)
    }
}
