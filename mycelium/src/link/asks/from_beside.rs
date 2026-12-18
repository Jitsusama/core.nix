//! A program's carry asked by a machine beside this one, which a
//! worker's end hands to its node.
//!
//! A node on a paid machine empties the machines beside it, and it
//! moves their sessions by a program's carry. A worker's end hears
//! such a machine as a worker and refuses it every carry before its
//! node is asked anything. Here it lets through the one a program
//! asks, and only from a machine something held to its name before
//! it said one: the end names that machine to its node as the one
//! that asks, and the node takes the carry only where that name is
//! its maker's or one root's file on this machine names
//! (`crate::node::asked_carry`). A name the far end's own hello
//! chose would be weighed against that file as readily as a true
//! one, so it is let through for none. The person's carry from such
//! a machine stays refused.

use crate::link::{End, Refused};
use crate::store::Store;

impl<S: Store> End<S> {
    /// Why a carry a worker asks is refused before it is answered,
    /// if it is: each but one a program asks (`asked`) from a
    /// machine beside this one held to its name
    /// ([`Self::beside_by_its_name`]), which is judged as it is
    /// answered ([`Self::carry`]).
    pub(in crate::link) fn carry_of_a_workers(&self, ask: u64, asked: bool) -> Option<Refused> {
        let judged = asked && self.beside_by_its_name();
        (!judged).then(|| self.refused(ask, "carries nothing for"))
    }

    /// Whether the other end is a machine beside this one that
    /// something held to its name before it said one
    /// ([`Self::held_to_its_name_ahead`]): the key its link came in
    /// by, pinned by a hand or from a way this machine's maker
    /// passed on, or this node's own dial of it by that name.
    pub(in crate::link) fn beside_by_its_name(&self) -> bool {
        self.asks_as_a_sibling() && self.held_to_its_name_ahead()
    }
}
