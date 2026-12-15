//! The sessions elsewhere a memory store let go: the latest of each
//! session a machine ran, with when it was let go, as the folders
//! keep it.

use super::Held;
use crate::store::{LetGo, Presence};

impl Held {
    /// Keeps `presence`, that of `session` which `machine` ran, among
    /// those let go, living no more and let go now, in place of any
    /// kept of that session and machine.
    pub(super) fn let_go(&mut self, session: &str, machine: &str, presence: Presence) {
        self.gone.retain(|one| {
            one.presence.session != session || one.presence.elsewhere.as_deref() != Some(machine)
        });
        self.gone.push(LetGo {
            presence: Presence {
                lives: false,
                unreachable_since: None,
                ..presence
            },
            at: jiff::Timestamp::now().as_millisecond(),
        });
    }
}
