//! The sessions elsewhere a memory store let go: the latest of each
//! session a machine ran, as the folders keep it.

use super::Held;
use crate::store::Presence;

impl Held {
    /// Keeps `presence`, that of `session` which `machine` ran, among
    /// those let go, living no more, in place of any kept of that
    /// session and machine.
    pub(super) fn let_go(&mut self, session: &str, machine: &str, presence: Presence) {
        self.gone
            .retain(|one| one.session != session || one.elsewhere.as_deref() != Some(machine));
        self.gone.push(Presence {
            lives: false,
            unreachable_since: None,
            ..presence
        });
    }
}
