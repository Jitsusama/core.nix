//! A line a program of this machine says that is no session.
//!
//! A session says under its own name, which its presence vouches
//! for on every machine. A program that is no session has no such
//! name, and one it borrows or makes up is no machine's to take: a
//! worker's line under it reaches nobody. So the node says the line
//! for it, under its own name, as it says a receptor's signal, and
//! writes the program's label beside it under `program`. A reader
//! tells such a line by both: a node's name, and a label only a
//! node writes.
//!
//! Every machine takes the line as this node's own, so only a
//! process of the node's own account has one said, and only one the
//! kernel puts in no hold here, since a session's line is said as
//! that session. Nobody answers to a node's name, so an answer by
//! address to such a line reaches nobody, and whoever says one is
//! told so as of any line.

use serde_json::json;

use crate::node::Shared;
use crate::store::Store;
use crate::wire::{Draft, Reply, Response, Saying};

/// How much of what a refused line says of itself a refusal quotes.
const SHOWN: usize = 32;

impl<S: Store> Shared<S> {
    /// Sends `draft` under this node's own name for the program
    /// that asks, which says it is `label`: vouched for first, as
    /// what the node says of itself is, with the label under
    /// `program`. It is not judged as a client's line is, since the
    /// name it goes under is one every far end takes.
    ///
    /// Refused, with nothing kept, where the label is none
    /// ([`Saying::label`]), where the draft names a sender or
    /// another realm, where the kernel names no process asking or
    /// one of another account than this node's, and where that
    /// process runs in a hold kept here.
    pub(in crate::node) fn said_by_a_program(&self, draft: &Draft, label: &str) -> Reply {
        let label = Saying::label(label)?;
        if let Some(why) = self.says_none_for(draft) {
            return Err(why);
        }
        let named = Draft {
            from: self.speaker(),
            ..draft.clone()
        };
        let (id, mut body) = self.drafted(&named)?;
        body["program"] = json!(label);
        self.vouch(&body)?;
        let sent = self.put(&id, &body)?;
        Ok(Response::Sent(Box::new(sent)))
    }

    /// Why the node says no line of `draft` for the process that
    /// asks, where it says none.
    fn says_none_for(&self, draft: &Draft) -> Option<String> {
        let machine = &self.machine;
        let shown = |said: &str| said.chars().take(SHOWN).collect::<String>();
        if !draft.from.is_empty() {
            return Some(format!(
                "a program's line names no sender, and this one names {:?}: {machine}'s node \
                 says it under its own name; say it with --program alone",
                shown(&draft.from)
            ));
        }
        if let Some(realm) = draft.realm.as_ref().filter(|realm| **realm != self.realm) {
            return Some(format!(
                "a program's line crosses no realm, and this one is for {:?}: {machine}'s \
                 node says it under its own name, which no flow carries; say it with no realm",
                shown(realm)
            ));
        }
        if self.client.is_none() {
            return Some(format!(
                "{machine} says no program's line where the kernel names no process asking, \
                 since it can't tell whose it is; say it at the node's own socket, on {machine}"
            ));
        }
        if self.client_user != Some(rustix::process::geteuid().as_raw()) {
            return Some(format!(
                "{machine} says no program's line for another account than its node's: \
                 every machine would take the line as {machine}'s own; say it as the node's \
                 account"
            ));
        }
        self.asker_is_held().then(|| {
            format!(
                "{machine} says no program's line for a process in a hold here: a session \
                 says under its own name; say it with --from and that name"
            )
        })
    }
}
