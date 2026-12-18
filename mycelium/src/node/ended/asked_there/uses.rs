//! What sessions use on another machine, asked of this node at its
//! own socket ([`crate::wire::Request::UsesOn`]) by whoever draws
//! what each session costs its machine: a node says what a hold's
//! scope uses of its own sessions alone
//! ([`crate::hold::uses`]), no link carries it beside a presence
//! and no record keeps it, so what runs on one machine learns that
//! of another's only by asking there.
//!
//! The node asks as it asks how sessions stand there ([`super`]):
//! over the link that reaches the machine now, once, dialling
//! nothing, a machine whose link it let rest no more than one it
//! never reached, and one ask out to a machine at a time, kept
//! apart from the asks how sessions stand, so a view that asks each
//! few seconds holds up no read of ended sessions. Nothing is asked
//! but when a socket's asker asks, so nothing moves while none
//! does.
//!
//! What comes back is the word of the machine a link here reaches
//! under that name, which chose each figure of it. So it is passed
//! on of the sessions asked alone, whole or not at all, each time
//! held to the shape a node says it in, and nothing this node does
//! goes by it. Every refusal opens with the machine's name, as
//! whoever asked said it and made fit to read, goes on as one of
//! the openings a reader tells them apart by
//! ([`crate::wire::uses`]), and ends on what to do.

use std::collections::BTreeMap;

use super::super::super::Shared;
use super::{AGAIN, ONCE_LINKED, plain, worded};
use crate::hold::uses::Uses;
use crate::link::starts::Unsent;
use crate::store::Store;
use crate::wire::uses::{BUSY, PAST, UNANSWERED, UNREACHED, from_before};
use crate::wire::{Reply, Response, Stands, UsesOn};

/// What says the ask is answered apart from every ask answered
/// without waiting.
pub(in crate::node) const ANSWERED_BY: &str =
    "what sessions use on another machine is answered by `uses_on`";

/// Whether the two times of `uses`, and the one of its trees where
/// it says them, are shaped as a node says them; its counts are
/// whole numbers or none by how they are read.
fn shaped(uses: &Uses) -> bool {
    let trees = uses.trees.as_ref();
    worded(&uses.at) && worded(&uses.since) && trees.is_none_or(|trees| worded(&trees.at))
}

impl<S: Store> Shared<S> {
    /// What each session `on` names uses on the machine it names:
    /// this machine's as this node says it of its own holds
    /// ([`Self::uses_of`]), and another's as the machine a link here
    /// reaches under that name answers, each id asked once and one
    /// it said none of left out.
    ///
    /// # Errors
    ///
    /// In words that open with the machine's name, where the ask
    /// names more than a link carries, one is out to the machine
    /// already, no link reaches it now, it or its link here is from
    /// before the ask, or it answered nothing that can be passed on.
    pub(in crate::node) async fn uses_on(&self, on: &UsesOn) -> Reply {
        let UsesOn { machine, sessions } = on;
        let named = plain(machine);
        if !Stands::named_within(sessions) {
            return Err(format!(
                "{named}{PAST}{} sessions use at most in one ask, each by an id of {} bytes at \
                 most, and this ask goes past that; ask of fewer in each ask, by their ids",
                Stands::MOST,
                Stands::ID_MOST
            ));
        }
        if *machine == self.machine {
            return Ok(Response::Uses(self.uses_of(sessions)));
        }
        let Some(_out) = self.lost.there.uses_out.to(machine) else {
            return Err(format!(
                "{named}{BUSY} at this node, and one is out to a machine at a time; ask again \
                 once that one is answered"
            ));
        };
        // Said before the link is looked for, so no rest is taken of
        // the machine between that look and the ask.
        let at_rest = self.asks.at_rest();
        let _asked = at_rest.asked_of(machine);
        if at_rest.rests(machine) || !self.asks.reached().contains(machine) {
            return Err(format!(
                "{named}{UNREACHED}, and this ask dials none; {ONCE_LINKED}"
            ));
        }
        match self.asks.uses(machine, sessions.clone()).await {
            Ok(Ok(Response::Uses(mut said))) => {
                let of = |id: &String| Some((id.clone(), said.remove(id)?));
                let passed: BTreeMap<String, Uses> = sessions.iter().filter_map(of).collect();
                if passed.values().all(shaped) {
                    Ok(Response::Uses(passed))
                } else {
                    Err(format!(
                        "{named}{UNANSWERED}what sessions use in words shaped as no node says \
                         them, so nothing of what it said is passed on; {AGAIN}"
                    ))
                }
            }
            Ok(Ok(_)) => Err(format!(
                "{named}{UNANSWERED}what sessions use with an answer to something else, so \
                 nothing of it is passed on; {AGAIN}"
            )),
            // This machine's own word that a build from before the
            // ask carries none: that node was asked nothing.
            Ok(Err(why)) if from_before(machine, &why) => Err(format!(
                "{}; ask again once both run a build that carries it, and `mycelium stood \
                 {named}` says the build it runs",
                plain(&why)
            )),
            Ok(Err(why)) => Err(format!(
                "{named}{UNANSWERED}nothing of what sessions use there: {}; {AGAIN}",
                plain(&why)
            )),
            Err(Unsent { why, .. }) => Err(format!(
                "{named}{UNANSWERED}nothing of what sessions use there: {}; {ONCE_LINKED}",
                plain(&why)
            )),
        }
    }
}
