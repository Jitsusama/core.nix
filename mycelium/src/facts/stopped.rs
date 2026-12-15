//! Since when a machine reads stopped, and on whose word: its
//! provider's, its own that it holds a node off, or a node's that it
//! let the machine's link rest.

use serde::{Deserialize, Serialize};

/// Since when, and on whose word, a machine reads
/// [`super::Readiness::Stopped`]:
/// its provider's, said by the way in to it, or, in what a node
/// answers of a machine out of reach, that machine's own that it holds
/// the node's off for a while ([`Stopped::holds_off`]), or the node's
/// own that it let the machine's link rest ([`Stopped::rests`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stopped {
    /// When it was first said stopped, in whole seconds since the epoch,
    /// kept while each later word says so again.
    pub since: i64,
    /// When its way in last said so, in whole seconds since the epoch, so
    /// a node reads it stopped only where its own way in said so since
    /// it began, not on a record left from before; one that doesn't say
    /// reads as said at the epoch, before any began. It lies in the record
    /// it vouches for, as the link marks lie beside the claims, where a
    /// session of this machine could write it too, so it keeps out a
    /// stale record, not a session set on faking a stop.
    #[serde(default)]
    pub said: i64,
    /// What its way in said, as its provider's own words, or the words
    /// the machine refused the node's hello by where it holds it off.
    pub by: String,
}

impl Stopped {
    /// Whether this is a machine that holds the node's own off for a
    /// while, by the words that end such a refusal
    /// ([`crate::link::membership::HOLD_OFF`]), not one its provider
    /// says is stopped: it runs still, and comes back by itself.
    #[must_use]
    pub fn holds_off(&self) -> bool {
        self.by.ends_with(crate::link::membership::HOLD_OFF)
    }

    /// Whether this is a machine whose link the node that answers let
    /// rest, by the words that end what it is said stopped by
    /// ([`crate::link::at_rest::SAID`]): nothing was on it, it runs
    /// still, and the node dials it again before anything is asked
    /// of it.
    #[must_use]
    pub fn rests(&self) -> bool {
        self.by.ends_with(crate::link::at_rest::SAID)
    }

    /// Whether the machine runs still, though it reads stopped: it
    /// holds the node's own off for a while, or the node let its
    /// link rest.
    #[must_use]
    pub fn runs_still(&self) -> bool {
        self.holds_off() || self.rests()
    }
}
