//! The sessions elsewhere a memory store let go: the latest of each
//! session a machine ran, with when it was let go, as the folders
//! keep it.

use super::Held;
use crate::store::{LetGo, Presence, Written};

impl Held {
    /// Keeps `presence`, that of `session` which `machine` ran, among
    /// those let go, as what it says and let go now, in place of any
    /// kept of that session and machine.
    pub(super) fn let_go(&mut self, session: &str, machine: &str, presence: &Presence) {
        (self.gone).retain(|one| one.session != session || one.machine != machine);
        self.gone.push(LetGo {
            session: presence.session.clone(),
            machine: machine.to_owned(),
            at: jiff::Timestamp::now().as_millisecond(),
            written: Written::of(&presence.body),
        });
    }
}
