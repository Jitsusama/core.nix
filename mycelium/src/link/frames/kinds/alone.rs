//! Whether a presence says its body alone, which `../kinds.rs`
//! keeps apart from itself for its length.

use serde_json::Value;

use super::Frame;

/// Whether a presence says no lease: an end says a stub with a list of
/// no leases, and a word that says no list says none either.
fn unleased(leases: Option<&[Value]>) -> bool {
    leases.is_none_or(<[Value]>::is_empty)
}

/// Whether `frame`, a presence, says its body alone: no lease, no
/// hold, no starter, no hold stood in before and no return beside
/// it. A word that is no presence says none of them, and is none.
/// What its node says it is stuck on is not weighed: this weighs a
/// worker's word of a session elsewhere, which is kept for the
/// node's list alone and in no store, so nothing is kept of such a
/// word there, one that bears it says no more that is taken than
/// one that doesn't, and it stands with it as it does at an end
/// older than the key.
/// Every word of a presence is named, so one added later is weighed
/// here or let by here by a line that says so.
pub(in crate::link) fn says_its_body_alone(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Presence {
            session: _,
            body: _,
            leases,
            held: None,
            stuck: _,
            started_by: None,
            held_before,
            returning: None,
            started_on,
        } if unleased(leases.as_deref()) && held_before.is_empty() && started_on.is_none()
    )
}
