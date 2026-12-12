//! The networks a node guards: a machine that reaches one of them is
//! held to a worker's rules, whatever else it says of itself.
//!
//! A machine says what it reaches and never which networks are
//! guarded: that is the word of the node of whoever judges it. A node
//! is started with the networks ([`Guarded::started_with`]) and says
//! them to whoever asks at its own socket
//! ([`crate::wire::Request::Guarded`]); a process that judges apart
//! from its node, as the end of a link and a command do, asks once
//! and keeps what it read, an answer or none, for its life
//! ([`Guarded::asked`]). One no node stands behind holds that none
//! answered ([`Guarded::of_no_node`]). A build that runs has those
//! three makers; a source test holds where each is named, how often
//! the value is built here and which functions this file gives it.
//!
//! Until a node can be started with a network, one name judges alone,
//! whatever was started with or answered ([`Guarded::holds`]): the
//! judging is as it was before this value, which is carried to each
//! judge so the name can leave the source once every node says it.

use crate::wire::{Request, Response};

/// The one network that is guarded whatever a node says, until every
/// node is started with it.
const ALWAYS: &str = "aquifer";

/// The networks a node guards, as it was started with them or as it
/// answered an ask for them; or that its node answered none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded(Said);

/// What a judge has of its node's word.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Said {
    /// The networks the node was started with, in the order given.
    Networks(Vec<String>),
    /// The node gave no answer to the ask: it is from before the ask,
    /// refused it, answered something else or answered nothing.
    Nothing,
}

impl Guarded {
    /// What a node guards, started with `networks` in that order.
    #[must_use]
    pub fn started_with(networks: Vec<String>) -> Self {
        Self(Said::Networks(networks))
    }

    /// What a node guards, by its own answer to the one ask `ask`
    /// puts to it; where it gives none, that it gave none, of which
    /// nothing is said.
    pub fn asked(ask: impl FnOnce(&Request) -> Option<Response>) -> Self {
        match ask(&Request::Guarded {}) {
            Some(Response::Guarded(networks)) => Self(Said::Networks(networks)),
            _ => Self(Said::Nothing),
        }
    }

    /// What a judge that no node stands behind has of one: that none
    /// answered it, as a link run with nothing of a node's is.
    #[must_use]
    pub const fn of_no_node() -> Self {
        Self(Said::Nothing)
    }

    /// The networks the node said, in its order; none where it said
    /// none or gave no answer.
    #[must_use]
    pub fn said(&self) -> &[String] {
        match &self.0 {
            Said::Networks(networks) => networks,
            Said::Nothing => &[],
        }
    }

    /// Whether a machine that reaches `network` is held to a worker's
    /// rules: only the one name, whatever the node said or didn't.
    #[must_use]
    pub fn holds(&self, network: &str) -> bool {
        match &self.0 {
            Said::Networks(_) | Said::Nothing => network == ALWAYS,
        }
    }

    /// What a node that was started with `networks` guards, for a
    /// test that judges.
    #[cfg(test)]
    pub(crate) fn of(networks: &[&str]) -> Self {
        Self(Said::Networks(
            networks.iter().map(|&one| one.to_owned()).collect(),
        ))
    }
}
