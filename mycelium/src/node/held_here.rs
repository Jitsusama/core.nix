//! A presence read as a session held on this machine: which hold of
//! the machine's holds its session, joins it or tends it, and what
//! that hold says of the window it is in and the terminals joined to
//! it.

use crate::record::Session;
use crate::{hold, mesh, store};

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
