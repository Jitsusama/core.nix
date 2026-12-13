//! The machines made for agents to share, as a node is asked of them
//! by either of the request's two words.
//!
//! The request says an earlier word and is to say `AgentMachines`
//! ([`crate::wire::AgentMachines`]). What asks a node may be a build
//! older or newer than the node, so the word moves in steps, readers
//! first: a node takes the request by either word, judges it the same
//! whichever brought it, and answers in the word it was asked in, so
//! what asked reads an answer it knows. Only once no node runs that
//! knows the earlier alone does a command say the later.

use super::Shared;
use crate::store::Store;
use crate::wire::{AgentMachines, AgentMachinesAct, AgentMachinesNamed, Reply, Response};

impl<S: Store> Shared<S> {
    /// Names `machine` one of the machines made for agents to share, or
    /// takes it out, or only says which machines are, as `act` asks,
    /// for whoever asks, as [`Self::machines_asked_by`] judges it:
    /// answered by the earlier word.
    pub(super) async fn machines_asked(
        &self,
        act: AgentMachinesAct,
        machine: Option<String>,
    ) -> Reply {
        // A session the person granted makes as the person, but names
        // a machine only as itself, so it opens no other agent's.
        let who = if matches!(act, AgentMachinesAct::List) {
            String::new()
        } else {
            let asker = self.asker_of_a_make().await;
            asker.granted.unwrap_or(asker.told)
        };
        self.machines_asked_by(act, machine, &who).await
    }

    /// As [`Self::machines_asked`], asked by the later word, and so
    /// answered in it: the same machines, under the key that says what
    /// they are. A refusal is the same words whichever word asked.
    pub(super) async fn machines_asked_later(&self, asked: AgentMachines) -> Reply {
        match self.machines_asked(asked.act, asked.machine).await {
            Ok(Response::Rooms { rooms: machines }) => {
                Ok(Response::AgentMachines(AgentMachinesNamed { machines }))
            }
            answered => answered,
        }
    }
}
