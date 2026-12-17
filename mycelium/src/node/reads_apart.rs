//! Which asks of the node's socket are answered apart from its
//! thread.

use crate::wire::Request;

/// Whether `request` only reads what the node keeps and is answered
/// whole in [`super::Shared::answer`], so its answer is made apart from
/// the node's thread ([`super::Shared::line_apart`]): the asks a
/// person's view and every session's harness make over and over, and
/// one that reads the disk for as long as its marks are many. The
/// worker socket answers its sessions' and machines' asks so too
/// ([`super::worker::reads::keep`]).
pub(super) fn read_apart(request: &Request) -> bool {
    matches!(
        request,
        Request::Machines
            | Request::Machine
            | Request::Sessions
            | Request::Shown
            | Request::Business
            | Request::Rests
            | Request::HoldsKept
            | Request::TakenUp {}
            | Request::Messages { .. }
    )
}
