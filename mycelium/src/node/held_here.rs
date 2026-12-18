//! A presence read as a session held on this machine: which hold of
//! the machine's holds its session, joins it or tends it, and what
//! that hold says of the window it is in and the terminals joined to
//! it; and, on a list of the sessions, what that hold's scope uses
//! and the bytes its session's log and work trees hold.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::Arc;

use super::asker::Processes;
use super::{Shared, spares};
use crate::record::Session;
use crate::store::Store;
use crate::{hold, mesh, store};

impl<S: Store> Shared<S> {
    /// Every session the node holds, as a list of them is answered:
    /// a copy of each, and on each of this machine's that a hold of
    /// its own keeps, what that hold's scope uses as the kernel
    /// counts it ([`hold::uses::lay`]), with the bytes of its
    /// session's log, and beside it what its work trees hold
    /// ([`Self::trees_laid`]). It is read
    /// once the node's lock is let go and laid on the copies alone,
    /// so no session held, and nothing a watch or a link is told,
    /// ever bears it. A machine that tells no control group of a
    /// process, as a Mac, lays none.
    pub(super) fn sessions_listed(&self) -> Vec<Session> {
        let mut sessions = self.lock().state.sessions();
        if let Processes::Folder(procs) = self.processes.kernel() {
            self.uses_laid(&mut sessions, procs);
            self.trees_laid(&mut sessions);
        }
        sessions
    }

    /// The line that answers a list of the sessions: the bytes
    /// [`Self::sessions_listed`] says, written whole as the answer.
    /// Only a session a laying may say the uses of
    /// ([`hold::uses::lays_on`]), or that says some as it is held, is
    /// copied, laid on as that list lays and written anew. Every
    /// other is the very one held, read and never changed, and is
    /// written from the line kept of it while it stands
    /// ([`super::session_made::written`]).
    ///
    /// # Errors
    ///
    /// When a session can't be written as JSON.
    pub(super) fn sessions_line(&self) -> io::Result<Vec<u8>> {
        let held = self.lock().state.shared_sessions();
        let mut laid: Vec<(usize, Session)> = Vec::new();
        if let Processes::Folder(procs) = self.processes.kernel() {
            let lays =
                |one: &Session| one.uses.is_some() || hold::uses::lays_on(one, &self.machine);
            let (places, mut copies): (Vec<usize>, Vec<Session>) = (held.iter().enumerate())
                .filter(|(_, one)| lays(one))
                .map(|(place, one)| (place, crate::state::copied(one)))
                .unzip();
            self.uses_laid(&mut copies, procs);
            self.trees_laid(&mut copies);
            laid = places.into_iter().zip(copies).collect();
        }
        #[cfg(test)]
        super::line_begins();
        self.sessions_made.written.line(&held, &laid)
    }

    /// Lays on each of `sessions` what its hold uses, as the kernel
    /// says it under `procs` ([`hold::uses::lay`]), its log sought
    /// where pi keeps this machine's sessions' logs: in the home of
    /// the account its launchers run them as, where that is another
    /// than the node's own, as pi keeps them where nothing tells it
    /// otherwise; and else where the node's own account has them.
    fn uses_laid(&self, sessions: &mut [Session], procs: &Path) {
        let held = hold::kept::held(&self.held);
        let theirs = self.launches_home.as_deref();
        let logs = theirs.map(|home| home.join(".pi").join("agent").join("sessions"));
        let own = std::env::home_dir();
        let logged = hold::uses::Logged {
            logs: logs.as_deref().unwrap_or(&self.logs),
            home: theirs.or(own.as_deref()),
        };
        let holds = (self.held.as_path(), held.as_slice());
        hold::uses::lay(sessions, &self.machine, holds, procs, logged);
    }

    /// Lays on each of `sessions` that says what its hold uses what
    /// its work trees hold on this machine's disk, as its disk guard
    /// last counted them ([`hold::uses::trees::lay`]): the trees the
    /// broker's records name it a holder of, read and believed as a
    /// judging of a run reads them ([`spares::recorded`]), on the
    /// thread a reading is made on and only where one is made. No
    /// tree is walked.
    fn trees_laid(&self, sessions: &mut [Session]) {
        let (runs, machine) = (Arc::clone(&self.runs), self.machine.clone());
        let recorded = move || spares::recorded(&runs.trees, &machine);
        hold::uses::trees::lay(sessions, &self.runs.trees.records, recorded);
    }

    /// What each session `named` uses, by its id, as a list of the
    /// sessions says it ([`Self::sessions_listed`]): of this
    /// machine's that a hold of its own keeps alone, so a session
    /// that list says no `uses` of, one of another machine's among
    /// them, is left out. Only the holds of the sessions named are
    /// read.
    pub(super) fn uses_of(&self, named: &[String]) -> BTreeMap<String, hold::uses::Uses> {
        let mut sessions = self.lock().state.sessions();
        sessions.retain(|session| named.contains(&session.id));
        if let Processes::Folder(procs) = self.processes.kernel() {
            self.uses_laid(&mut sessions, procs);
            self.trees_laid(&mut sessions);
        }
        let used = |session: Session| Some((session.id, *session.uses?));
        sessions.into_iter().filter_map(used).collect()
    }
}

/// A presence as a session, with what holds it here and the window it is
/// in. A hosted session is held too when a holder here joins it, as
/// Joel's own window does once its pi handed it to a host.
#[cfg(test)]
pub(super) fn session_held(
    presence: &store::Presence,
    machine: &str,
    held: &[hold::Held],
) -> Option<Session> {
    session_held_by(presence, machine, hold_of(presence, held))
}

/// A presence as a session, with what `holding`, the hold found for
/// it here, says of the window it is in: its own hold, one that
/// joins it or one whose tender says it tends it
/// ([`super::tends`]).
pub(super) fn session_held_by(
    presence: &store::Presence,
    machine: &str,
    holding: Option<&hold::Held>,
) -> Option<Session> {
    let mut session = mesh::session(presence, machine)?;
    if let Some(one) = holding {
        session.held = Some(one.id.clone());
        // A held session is in whichever window joined it last and is
        // still joined, or in none.
        session.window = one.windows.last().cloned();
        // And as many terminals are joined to it as its holder counts,
        // said which window each is or not.
        session.joined = one.joined;
        session.unjoined_since = one.unjoined_since.clone().filter(|_| one.joined == Some(0));
    }
    Some(session)
}

/// What of `held` holds `presence`'s session here, or joins it.
pub(super) fn hold_of<'held>(
    presence: &store::Presence,
    held: &'held [hold::Held],
) -> Option<&'held hold::Held> {
    mesh::held_by(presence, held).or_else(|| mesh::joined_by(presence, held))
}
