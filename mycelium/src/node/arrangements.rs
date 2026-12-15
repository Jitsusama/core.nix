//! What the person arranges with an author for a repository of a
//! host, as the node keeps it and as a surface asks it at the node's
//! socket.
//!
//! An arrangement is the person's proved say, so one is kept only of
//! an ask whose surface the node proves ([`super::asker::surface`]);
//! any other is refused and nothing is kept. The node names its person
//! and stamps the instant itself, so no asker says either.

mod kept;

pub(super) use kept::{Arrangements, KIND, LIVE};

use super::Shared;
use crate::store::Store;
use crate::wire::{Arrange, Reply};

impl<S: Store> Shared<S> {
    /// Keeps what the person arranges with an author as `asked` says
    /// it, and answers the arrangement as kept.
    pub(super) async fn arrange_asked(&self, _asked: Arrange) -> Reply {
        todo!()
    }
}
