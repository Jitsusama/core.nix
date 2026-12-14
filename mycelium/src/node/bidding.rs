//! What the person bids of a post in their name on a change, as the
//! node keeps it and as a surface asks it at the node's socket.
//!
//! A bidding is the person's proved say, so one is kept only of an ask
//! whose surface the node proves ([`super::asker::surface`]); any other
//! is refused and nothing is kept. The node names its person and stamps
//! the instant itself, so no asker says either.

mod kept;

pub(super) use kept::{Biddings, KIND};

use super::Shared;
use crate::store::Store;
use crate::wire::{Bid, Reply};

impl<S: Store> Shared<S> {
    /// Keeps what the person bids on a change as `asked` says it, and
    /// answers the bidding as kept.
    pub(super) async fn bid_asked(&self, _asked: Bid) -> Reply {
        todo!()
    }
}
