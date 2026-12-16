//! How the holds a machine's relayed starts began on another ended,
//! over the link between the two. Stand-ins that let the cases of
//! `biddings/tests/ends.rs` build: the change that follows replaces
//! each.

use crate::link::membership::Hello;
use crate::link::presence::told::started::Unasked;
use crate::link::starts::Asks;
use crate::wire::relayed_ended::{Answered, HoldEnded};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;

/// The book of starts of this machine's node, as an end the node
/// keeps in its own process reads and writes it.
pub trait Book: Send + Sync {
    /// How the holds on this machine whose newest start `from`
    /// relayed ended.
    fn relayed_ended(&self, from: &str) -> Answered;
    /// Keeps how holds on `from` `ended`: how many starts say an end
    /// from now, and how many of those its file took no line of.
    fn ended_from(&self, from: &str, ended: &[HoldEnded]) -> (usize, usize);
}

impl Asks {
    /// A stand-in until the change that follows hands each link the
    /// node's book.
    pub fn ends_read_of(&self, _book: Arc<dyn Book>) {
        todo!("the change that follows hands a link its node's book of starts")
    }

    /// A stand-in for the book the node handed its links: none until
    /// the change that follows keeps the one handed.
    #[cfg(test)]
    pub(crate) fn ends_read(&self) -> Option<Arc<dyn Book>> {
        None
    }
}

/// A stand-in for how often at the most an end asks.
pub(in crate::link) const ASKED_EVERY: Duration = Duration::from_secs(45);

/// A stand-in for what an end holds of asking and telling.
pub(in crate::link) struct Ends;

impl Ends {
    /// A stand-in.
    pub(in crate::link) fn opening(_other: &Hello) -> Self {
        todo!("the change that follows reads whether the other end takes a telling")
    }

    /// A stand-in.
    pub(in crate::link) fn due(&self, _tells: bool, _now: Instant) -> bool {
        todo!("the change that follows says when an end asks")
    }

    /// A stand-in.
    pub(in crate::link) fn asked(&mut self, _now: Instant) {
        todo!("the change that follows notes an ask")
    }

    /// A stand-in.
    pub(in crate::link) fn learned(
        &mut self,
        _tells: bool,
        _found: Result<Answered, Unasked>,
    ) -> (Vec<HoldEnded>, Option<Unasked>) {
        todo!("the change that follows says what an end tells of an answer")
    }
}
