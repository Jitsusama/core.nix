//! A bidding a link heard from the machine at its other end, as the
//! link's end hands it to this node to keep. A stand-in: its cases
//! come first.

use super::super::Shared;
use crate::store::Store;
use crate::wire::{Bidden, Response};

impl<S: Store> Shared<S> {
    /// Takes the bidding `heard` says a link heard.
    pub(in crate::node) fn bidden_asked(&self, _heard: Bidden) -> Result<Response, String> {
        todo!("taken from the node's own process alone")
    }
}
