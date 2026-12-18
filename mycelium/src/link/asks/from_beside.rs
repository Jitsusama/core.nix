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
//!
//! A cell that started a lane on this machine asks its carry from
//! the machine it stands on, a worker beside this one as often as
//! not. Such a carry is let through as that cell's end of the lane
//! is, from a sibling a key proved, and the node judges it by its
//! own book of who began each hold (`crate::node::asked_carry`).

use crate::carry::Standing;
use crate::link::{End, Refused, asked_said, starts};
use crate::store::Store;
use crate::wire::{ByAProgram, CarryStart, Request};

impl<S: Store> End<S> {
    /// Why a carry a worker asks is refused before it is answered,
    /// if it is: each but one a program asks (`asked`) from a
    /// machine beside this one held to its name
    /// ([`Self::beside_by_its_name`]), and one a lane's starter asks
    /// from a sibling a pinned key proved, as its end of that lane is
    /// let ([`Self::starts_for_a_sibling`]). Each is judged as it is
    /// answered ([`Self::carry`]).
    pub(in crate::link) fn carry_of_a_workers(
        &self,
        ask: u64,
        asked: Option<&ByAProgram>,
    ) -> Option<Refused> {
        let starters = asked.is_some_and(|by| by.starter.is_some());
        let judged = match asked {
            Some(_) if starters => self.starts_for_a_sibling(),
            Some(_) => self.beside_by_its_name(),
            None => false,
        };
        (!judged).then(|| self.refused(ask, "carries nothing for"))
    }

    /// Hands this machine's node the carry to `to` of the lane here
    /// that `asked` names the starter of, a cell on the other end's
    /// machine, away from the link's own work: one ask of its own
    /// ([`Request::CarryStart`]) naming the other end as the machine
    /// asked from, which the node judges by its own book of who
    /// began each hold and answers once the lane's session is told
    /// or refused. A node from before that ask answers that it knows
    /// none, so the word of who asks never reaches one under a
    /// request that would carry on its maker's word. This end runs
    /// no step of such a carry, and each refusal of its own
    /// ([`Self::starters_carry_refused`]) is answered before the
    /// node is asked anything.
    pub(in crate::link) fn starters_carry(
        &self,
        ask: u64,
        (quest, to): (String, String),
        checked: bool,
        asked: ByAProgram,
    ) {
        let answering = self.answering.clone();
        let (here, other) = (&self.here, &self.other);
        let said = format!("carry {quest} to {to}");
        let refused = self.starters_carry_refused(checked, &quest, asked.standing);
        let node = match (refused, self.node.clone(), asked.starter) {
            (None, Some(node), Some(starter)) => Ok((node, starter)),
            (None, ..) => Err(format!("{here} carries no sessions over this link")),
            (Some(why), ..) => Err(why),
        };
        let (node, starter) = match node {
            Ok(found) => found,
            Err(why) => {
                let outcome = format!(", for a lane's starter there, refused: {why}");
                said!("{}", asked_said(other, here, &said, &outcome));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let outcome = ", for a lane's starter there, handed to its node to judge by its own book";
        said!("{}", asked_said(other, here, &said, outcome));
        let carry = CarryStart {
            quest,
            to,
            from: other.clone(),
            unit: asked.unit,
            why: asked.why,
            starter,
        };
        tokio::spawn(async move {
            let reply = starts::carry_asked(node, Request::CarryStart(carry)).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Why the carry of `quest`'s sessions that a lane's starter on
    /// the other end's machine asks is refused before this machine's
    /// node is asked anything, if it is: one said with `checked`,
    /// since no node both saw the person ask and asks for a cell; one
    /// that says how long its order stands or takes one back
    /// (`standing`), which a starter orders neither of; and
    /// one over a link nothing proved, by the key it came in by or as
    /// a sibling machine is ([`Self::hears_a_proven_sibling`]), as a
    /// starter's end is refused. A worker a provider lent is taken
    /// for none: no carry is asked of one.
    fn starters_carry_refused(
        &self,
        checked: bool,
        quest: &str,
        standing: Standing,
    ) -> Option<String> {
        let (here, other) = (&self.here, &self.other);
        if checked {
            return Some(format!(
                "{here} carries none of {quest}'s sessions for {other}, which said both \
                 that it saw the person ask and that a session of its own asks: ask as one"
            ));
        }
        if standing != Standing::default() {
            return Some(format!(
                "{here} carries none of {quest}'s sessions for {other}, which said an \
                 order that stands or one taken back for a lane's starter, who orders \
                 neither: ask the carry alone"
            ));
        }
        if self.proven || self.hears_a_proven_sibling() {
            return None;
        }
        Some(self.unproved_beside(format!(
            "{here} carries a lane for its starter only when asked over a link its key \
             proved, which this one isn't"
        )))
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
