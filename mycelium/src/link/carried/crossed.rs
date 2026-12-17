//! A piece of what a run or a session's entries say, as the node
//! hands it on from a link the other machine dialled, and what its
//! asker hears where the ask is let go before it ended; which
//! `../carried.rs` keeps apart from itself for its length.

use crate::link::Piece;
use crate::wire::{Entered, Ran};

/// A piece of what a run or a session's entries say, as the node
/// hands it on from a link the other machine dialled.
pub(super) trait Crossed: Piece {
    /// What its asker hears where the ask made of `machine` is let
    /// go before it ended.
    fn let_go(machine: &str) -> Self;
}

impl Crossed for Ran {
    fn let_go(machine: &str) -> Self {
        Self::Failed(format!(
            "the run asked of {machine} was let go before it ended: its link here dropped, or \
             said more of it than was taken"
        ))
    }
}

impl Crossed for Entered {
    fn let_go(machine: &str) -> Self {
        Self::Failed(format!(
            "the entries asked of {machine} were let go before they ended: its link here \
             dropped, or said more of them than was taken"
        ))
    }
}
