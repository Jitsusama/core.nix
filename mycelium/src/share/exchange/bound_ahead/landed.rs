//! Whether a session's ahead file landed on the worker it is bound
//! to, read on the machine the session leaves.

use super::{Places, is_quest, session_name, sibling_name};

impl Places {
    /// Whether the ahead file of `session`, of hypha `id`, landed on
    /// the worker `to` that this machine, `machine`, bound it to
    /// ([`Self::bind_ahead`]).
    #[must_use]
    pub fn ahead_landed(&self, machine: &str, id: &str, session: &str, to: &str) -> bool {
        // Nothing tells this machine that one landed, so none reads so.
        let named = is_quest(id) && session_name(session) && sibling_name(to);
        named && self.own_handover(machine, id).as_os_str().is_empty()
    }
}

/// Lets go all that the node at `places` bound, as a node begun
/// again holds none of it: memory alone keeps it.
#[cfg(test)]
pub(in crate::share::exchange) fn begun_again(places: &Places) {
    super::bindings().remove(&places.state);
}
