//! Stand-ins for what an end tells the other end of the biddings its
//! own node keeps, which the cases ask for: no end tells one yet.

use crate::facts::Here;
use crate::link::starts::Asks;
use serde_json::Value;
use std::sync::Arc;

/// What wakes each link's end the node keeps. A stand-in.
#[derive(Debug, Clone, Default)]
pub(in crate::link) struct Woke;

impl Woke {
    /// Notes that the node said this machine moved. A stand-in.
    pub(in crate::link) fn moved(&mut self, _here: Option<Here>) {
        todo!("each move the node says counted as another")
    }
}

/// What one end holds of telling the other its node's biddings. A
/// stand-in.
#[derive(Debug, Default)]
pub(super) struct Telling;

impl Telling {
    /// Whether the node said a move since this end last looked. A
    /// stand-in.
    pub(super) fn moved(&mut self, _woke: &Woke) -> bool {
        todo!("a wake is a move only where the node said one since")
    }
}

impl Asks {
    /// Hands each link the node keeps every bidding that stands. A
    /// stand-in.
    pub fn biddings_told(&self, _standing: Arc<Vec<Value>>) {
        todo!("each kept end tells the other end those it hasn't")
    }

    /// What the node last handed its links to tell. A stand-in.
    pub(crate) fn biddings_handed(&self) -> Option<Arc<Vec<Value>>> {
        todo!("what the node handed last")
    }
}
