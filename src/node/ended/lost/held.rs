//! Which holds a session was last seen running in, read of what the
//! telling of lost sessions keeps ([`Telling::seen_in`]) and moving
//! nothing of it.

use std::sync::PoisonError;

use super::Telling;

impl Telling {
    /// The holds here this node last saw `session` running in, each
    /// with whether it is the session's own and not one it only says
    /// it is joined in: as the last look that took them in left
    /// them, so none of a hold whose end is kept no more, and none
    /// at all on a node started since.
    #[must_use]
    pub fn held_in(&self, session: &str) -> Vec<(String, bool)> {
        let seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        (seen.iter())
            .filter(|(_, one)| one.id == session)
            .map(|(held, one)| (held.clone(), one.own))
            .collect()
    }
}
