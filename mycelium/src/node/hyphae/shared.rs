//! Whether this node still shares each hypha a look indexes, which it
//! does while its own folder keeps a ledger of the hypha. That folder
//! is the node's account's alone on a worker machine, so a session
//! there has only the node's word of it, and a hypha's record says
//! it to every reader of the index.
//!
//! A look lists the ledgers once, before it walks the store, and each
//! record it makes is read against that listing: no ledger is opened
//! or measured, and none is asked for by its hypha. So a record says
//! what stood as its look began, and one made in a look that couldn't
//! list the ledgers says nothing sooner than say none stands.

use std::io;
use std::path::Path;

use super::walk::{Indexed, Most, OnDisk, Read, Walk, index_sharing};
use crate::share::ledger::Ledgers;

/// The walk of a store's folders on this machine's disk, each record
/// saying whether this node keeps a ledger of its hypha.
pub(super) struct Sharing {
    /// The ledgers of what this node shares.
    ledgers: Ledgers,
}

impl Sharing {
    /// The walk whose records say which hyphae are among `ledgers`.
    pub(super) fn among(ledgers: Ledgers) -> Self {
        Self { ledgers }
    }
}

impl Walk for Sharing {
    fn index(&self, store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed> {
        // A listing that fails is none, and no fault of the look: the
        // store of hyphae is indexed all the same, and the share's own
        // readers of that folder say what is wrong with it.
        let shared = self.ledgers.quests().ok();
        index_sharing(&OnDisk, shared.as_deref(), store, read, most)
    }
}
