//! What a cell holds while senses it newly says wait for room to be
//! taken.
//!
//! What a cell newly senses is taken whole or not at all, so until
//! there is room it holds only what it both sensed and senses
//! ([`stood`]). That bounds which senses it holds, and nothing of how
//! it is judged: the fence it is held to is the one the gathering
//! judged it at as it waits. A cell judged stricter since it last
//! stood, held at the fence it left, would be asked of the machine
//! that made this one at that looser fence ([`super::to_maker`]) and
//! told what that machine answers there
//! ([`crate::node::sensed::Tray::told_by_maker`]), for as long as its
//! senses waited.

use super::Cell;

/// What a cell holds while senses it newly says wait to be taken: what
/// it sensed `before` and senses `after`, taken and refused, under the
/// address it has and at the fence it is judged at as it waits, with
/// why that couldn't be told where it couldn't. None where that is
/// nothing.
pub(super) fn stood(before: Option<&Cell>, after: Option<&Cell>) -> Option<Cell> {
    let (before, after) = before.zip(after)?;
    let mut stands = before.clone();
    stands.address.clone_from(&after.address);
    (stands.fence, stands.untold) = (after.fence, after.untold);
    stands.taken.retain(|wanted| after.taken.contains(wanted));
    stands
        .refused
        .retain(|refused| after.refused.contains(refused));
    (!stands.taken.is_empty() || !stands.refused.is_empty()).then_some(stands)
}
