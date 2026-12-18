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
//! Every machine takes the line as this node's own, so it is said
//! for two askers alone. One is a process of the node's own account
//! that the kernel puts in no hold here, at the node's own socket,
//! under any label the machine's declaration gives no other account.
//! The other is a process of an account that declaration names for
//! programs (`accounts.rs`), at the worker socket, under a label of
//! that account's own: to peers and groups and not to the whole
//! machine, and as no hold or pivot, since a line under a node's
//! name that stops sessions is the node's account's alone to have
//! said; and a question to peers by address alone, since one said
//! to a group asks an answer of every session in it at once. A
//! session's line is said as that session by either road.
//!
//! Nobody answers to a node's name, so an answer by address to such
//! a line reaches nobody. An answer that names the line in `re` is
//! carried to the machine whose node said it, where a program of a
//! declared account reads it by a watch of its label.

use std::collections::BTreeSet;

use serde_json::json;

use super::accounts::{self, Rows};
use crate::group::Group;
use crate::mesh;
use crate::node::Shared;
use crate::record::Intent;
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
    /// one of another account than this node's, where that process
    /// runs in a hold kept here, and where the machine's declaration
    /// names the label for another account, whose alone it is.
    pub(in crate::node) fn said_by_a_program(&self, draft: &Draft, label: &str) -> Reply {
        let label = Saying::label(label)?;
        if let Some(why) = self
            .no_programs_line(draft)
            .or_else(|| self.says_none_for())
        {
            return Err(why);
        }
        if let Some(account) = self.programs(None).named_for(label) {
            return Err(format!(
                "{} says no line as {label} for its node's account: its declaration names \
                 that label in a row of account {account}; say it under a label no row of its \
                 \"programs\" names",
                self.machine
            ));
        }
        self.says_as(draft, label)
    }

    /// Sends what `said` drafts under this node's own name for a
    /// process of `account`, which the kernel named at the worker
    /// socket, where that socket answers the sessions of the account
    /// `sessions`: as [`Self::said_by_a_program`] says a line, under
    /// the label it names.
    ///
    /// Refused, with nothing kept, where it names no label or one
    /// the machine's declaration doesn't give `account`
    /// ([`Self::label_of`]), where the draft names a sender or
    /// another realm, where it is a hold, a pivot or for the whole
    /// machine, and where it is a question that names a group.
    pub(in crate::node) fn said_for_an_account(
        &self,
        account: u32,
        sessions: u32,
        said: &Saying,
    ) -> Reply {
        let Some(label) = said.program.as_deref() else {
            return Err(format!(
                "{} says a line for account {account} only under a label its declaration \
                 gives that account; say it with --program and the label",
                self.machine
            ));
        };
        let label = self.label_of(account, sessions, label)?;
        if let Some(why) = (self.no_programs_line(&said.draft)).or_else(|| self.wider(&said.draft))
        {
            return Err(why);
        }
        self.says_as(&said.draft, &label)
    }

    /// `label` where it is a label the machine's declaration gives
    /// `account`, read now, so a declaration that changes holds for
    /// the next line of a connection that stands; or why `account`
    /// says and watches nothing under it.
    pub(in crate::node) fn label_of(
        &self,
        account: u32,
        sessions: u32,
        label: &str,
    ) -> Result<String, String> {
        let label = Saying::label(label)?;
        let rows = self.programs(Some(sessions));
        let given = rows.labels_of(account);
        if given.is_some_and(|given| given.contains(label)) {
            return Ok(label.to_owned());
        }
        let machine = &self.machine;
        Err(given.and_then(BTreeSet::first).map_or_else(
            || {
                format!(
                    "{machine} says and watches nothing for account {account}, which its \
                     declaration gives no label: have a row of its \"programs\" name that \
                     account and {label}, and ask again"
                )
            },
            |first| {
                format!(
                    "{machine} says and watches nothing as {label} for account {account}: \
                     its declaration gives that account other labels, {first} among them; \
                     ask under one of those"
                )
            },
        ))
    }

    /// What the machine's declaration says of the accounts its
    /// programs run as, read as the worker socket reads it where
    /// `sessions` is the account that socket answers.
    pub(in crate::node) fn programs(&self, sessions: Option<u32>) -> Rows {
        let node = rustix::process::geteuid().as_raw();
        accounts::rows(&self.declared, &self.runs.declarers, node, sessions)
    }

    /// Says `draft` under this node's own name with `label` under
    /// `program`, vouched for first.
    fn says_as(&self, draft: &Draft, label: &str) -> Reply {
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

    /// Why `draft` is no program's line, where it isn't: it names a
    /// sender or another realm.
    fn no_programs_line(&self, draft: &Draft) -> Option<String> {
        let machine = &self.machine;
        let shown = |said: &str| said.chars().take(SHOWN).collect::<String>();
        if !draft.from.is_empty() {
            return Some(format!(
                "a program's line names no sender, and this one names {:?}: {machine}'s node \
                 says it under its own name; say it with --program alone",
                shown(&draft.from)
            ));
        }
        let realm = draft.realm.as_ref().filter(|realm| **realm != self.realm)?;
        Some(format!(
            "a program's line crosses no realm, and this one is for {:?}: {machine}'s \
             node says it under its own name, which no flow carries; say it with no realm",
            shown(realm)
        ))
    }

    /// Why `draft` is more than a declared account's program says,
    /// where it is: a hold, a pivot, a line for the whole machine,
    /// or a question that names a group, which would ask an answer
    /// of every session in it at once.
    fn wider(&self, draft: &Draft) -> Option<String> {
        let machine = &self.machine;
        let stops = matches!(draft.intent, Some(Intent::Hold | Intent::Pivot));
        let whole = |group: &Group| mesh::machine_wide(&mesh::target_for(group));
        if stops || draft.groups.iter().any(whole) {
            return Some(format!(
                "{machine} says a declared account's line to a peer as an fyi, a finding or \
                 a question and to a group as an fyi or a finding, and this one is a hold, \
                 a pivot or for the whole machine: say it as one of those"
            ));
        }
        let asks = draft.intent == Some(Intent::Question);
        let targets = draft.groups.iter().map(mesh::target_for);
        let group = targets.filter(|_| asks).find(|to| !to.starts_with('@'))?;
        let group = group.chars().take(SHOWN).collect::<String>();
        Some(format!(
            "{machine} says a declared account's question to peers by address alone, and \
             this one names the group {group}: put it to each peer by address, or say it \
             to the group as an fyi or a finding"
        ))
    }

    /// Why the node says no line for the process that asks at its
    /// own socket, where it says none.
    fn says_none_for(&self) -> Option<String> {
        let machine = &self.machine;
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
