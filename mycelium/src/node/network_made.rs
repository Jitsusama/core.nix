//! The records a making makes of what the node holds, as the networks
//! view reads it: what the networks formed are kept up by, and what the
//! view's own records are made from.

use std::collections::BTreeMap;

#[cfg(test)]
use super::MODELS_MADE;
use super::{Holding, Shared, Standing, standing, worker};
use crate::daemon;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The records `making` makes of what the node holds, as the networks
    /// view reads it, with the networks of ties `woven`, each session
    /// standing as it does here, made anew: for the making the networks
    /// formed are kept up by, which weaves none and keeps nothing.
    pub(super) fn made_records(
        &self,
        making: fn(&Holding<'_>, &Standing<'_>) -> BTreeMap<String, daemon::Record>,
        woven: &[crate::networks::woven::Woven],
    ) -> BTreeMap<String, daemon::Record> {
        let teams = self.team_records();
        let machines = self.machine_records();
        let receptors = self.receptor_records();
        let builders = self.builder_records();
        let parked = worker::stands::parked_here(&self.parked, &self.held);
        let mut sessions = self.lock().state.sessions();
        self.arrivals.named(&mut sessions);
        let standing = |session: &Session| {
            let here = session.machine == self.machine;
            standing::standing(session, here, &parked, &self.boot)
        };
        let holding = Holding {
            machine: &self.machine,
            teams: &teams,
            sessions: &sessions,
            machines: &machines,
            receptors: &receptors,
            builders: &builders,
            formed: &self.formed,
            woven,
        };
        #[cfg(test)]
        MODELS_MADE.set(MODELS_MADE.get() + 1);
        making(&holding, &standing)
    }
}
