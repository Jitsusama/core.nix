//! Who is told of a carry: the cell that orchestrates its quest and
//! the cell that started each of its sessions.

use std::collections::BTreeMap;
use std::io;

use super::super::{FailedHere, Shared};
use crate::carry::{Moved, chain, ease, kept, settle};
use crate::forage;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Tells the cell that orchestrates `quest` that the carry of
    /// `sessions` to `to` failed as `failed` says, with what this node
    /// did here of it (`here_again`), where one of those sessions
    /// doesn't run here again and that cell isn't among `told`, the
    /// carry's orderer and the address its asker goes by, nor one of
    /// the sessions. A session that asked its own carry is told at its
    /// own address, which it reads no more once closed, and a carry
    /// this node made to ease its machine was ordered by no address, so
    /// until 9 December 2026 such a session rested closed with why in
    /// this log alone. What it gives: whoever
    /// answers for the work hears that it stopped, and why. The cell
    /// is the one this node's own record of orchestrations names
    /// ([`Self::orchestrator_of`]), never the one the session's
    /// presence names, which would have a session choose whom the
    /// node speaks to. A node keeps only what an orchestrator's session
    /// told it over its own connection, and no link carries that
    /// record, so where the quest's orchestrator runs on another
    /// machine, as where the person alone heads it, this node's record
    /// names none: nobody more is told, and the log says so. Told as a
    /// finding, in the one call a carry fails in; a node stopped
    /// between keeping the failure and this tells once it is started
    /// again ([`Self::tell_failed_untold`]). The log says where it
    /// can't be told.
    pub(in crate::node) fn tell_orchestrator(
        &self,
        sessions: &[Session],
        (quest, names, to): (&str, &str, &str),
        told: [Option<&str>; 2],
        (failed, here_again): (Option<&(String, String)>, &FailedHere),
    ) {
        if sessions.iter().all(|one| here_again.told(&one.address)) {
            return;
        }
        let carried = sessions.iter().map(|one| one.address.as_str());
        let heard: Vec<&str> = told.into_iter().flatten().chain(carried).collect();
        let after = here_again.said(&self.machine, to);
        self.tell_orchestrating((quest, names, to), (told[0], &heard), failed, ("", &after));
    }

    /// The carry of `names`, sessions of `quest`, by this machine's
    /// node to `to`, as a telling names it: the one place the three
    /// this node's tellings are handed in a row are given their names.
    pub(in crate::node) fn told_of<'a>(
        &'a self,
        (quest, names, to): (&'a str, &'a str, &'a str),
    ) -> Moved<'a> {
        let here = self.machine.as_str();
        Moved {
            quest,
            names,
            here,
            to,
        }
    }

    /// Tells the cell that orchestrates `quest`, by this node's own
    /// record ([`Self::orchestrator_of`]), that the carry of `names`
    /// to `to`, which `by` ordered, `failed`, as a finding, between
    /// the words `before` and `after`; nothing where that cell is
    /// among `heard`, those told already or carried. Where the record
    /// names nobody or can't be read, nobody is told and the log says
    /// so, as it does where the cell can't be told.
    pub(in crate::node) fn tell_orchestrating(
        &self,
        (quest, names, to): (&str, &str, &str),
        (by, heard): (Option<&str>, &[&str]),
        failed: Option<&(String, String)>,
        (before, after): (&str, &str),
    ) {
        let orchestrator = match self.orchestrator_of(quest) {
            Ok(Some(orchestrator)) => orchestrator,
            Ok(None) => {
                said!(
                    "no cell that orchestrates {} is told that its carry to {to} failed and \
                     left a session of it closed here: this node's record of orchestrations \
                     names none, as of a hypha the person alone heads or one whose \
                     orchestrator runs on another machine",
                    quest.escape_debug()
                );
                return;
            }
            Err(error) => {
                said!(
                    "this node's record of orchestrations can't be read, so whoever \
                     orchestrates {} isn't told that its carry to {to} failed: {error}",
                    quest.escape_debug()
                );
                return;
            }
        };
        if (heard.iter()).any(|one| one.eq_ignore_ascii_case(&orchestrator)) {
            return;
        }
        let by = self.ordered_said(by);
        let mut said = before.to_owned();
        let carry = self.told_of((quest, names, to));
        said.push_str(&crate::carry::orchestrator_said(carry, &by, failed));
        said.push_str(after);
        if let Err(error) = self.tell_found(&orchestrator, said) {
            said!(
                "{} can't be told that a carry of {}, which it orchestrates, failed: {error}",
                orchestrator.escape_debug(),
                quest.escape_debug()
            );
        }
    }

    /// How who ordered a carry, `by`, is said to a cell that didn't:
    /// this machine's node as its node, since its own name is no
    /// address, the person as the person, and any other escaped, as
    /// the record holds it. It says no more of what the node carried
    /// for: it carries to ease its machine, and at the asking of a
    /// program on the machine that made it ([`Self::carry_asked`]),
    /// and the carry's own line says which.
    fn ordered_said(&self, by: Option<&str>) -> String {
        match by {
            Some(by) if by == ease::by(&self.machine) => {
                format!("{}'s node", self.machine)
            }
            Some(crate::carry::BY_THE_PERSON) => "the person".to_owned(),
            by => by.unwrap_or_default().escape_debug().to_string(),
        }
    }

    /// Tells the cell that started each session of the failed carry to
    /// `to` that doesn't run here again what its orderer was told, in
    /// words that say it hears as the cell that started it. This
    /// node's record names no orchestrator that runs on another
    /// machine ([`Self::tell_orchestrator`]), so until 9 December 2026
    /// a session such a cell started rested closed with nobody far
    /// told. What it gives: the cell that started the work, most often
    /// the one that orchestrates it, hears that it stopped, wherever
    /// that cell runs. The starter is the one the carry's own line
    /// keeps (`starter`, [`Self::starter_left`]): this node's reading
    /// of its book as the carry was kept, and no session's word. It is
    /// who started the session, which need not be who orchestrates its
    /// quest, so the words say which it is told as. Nothing where the
    /// line names none, as of a session the person started, nor where
    /// that cell is among `told`, the carry's orderer and the address
    /// its asker goes by, is the quest's orchestrator by this node's
    /// record, or is a session carried. The lines read are the ones
    /// [`Self::keep_failed`] marked; where the record can't be read
    /// nobody is told so, and the log says that and why.
    pub(in crate::node) fn tell_starters(
        &self,
        (quest, to): (&str, &str),
        told: [Option<&str>; 2],
        (failed, here_again): (Option<&(String, String)>, &FailedHere),
    ) {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        let carries = match kept::read(&self.carries, since) {
            Ok(carries) => carries,
            Err(error) => {
                said!(
                    "nobody is told as the cell that started a session of {}'s failed carry \
                     to {to}, since this node's record of carries can't be read: {error}",
                    quest.escape_debug()
                );
                return;
            }
        };
        let marked = || (carries.iter()).filter(|carry| here_again.kept.contains(&carry.id));
        let orchestrator = self.orchestrator_of(quest).ok().flatten();
        let heard: Vec<&str> = (told.into_iter().flatten())
            .chain(orchestrator.as_deref())
            .chain(marked().map(|carry| carry.said("address")))
            .collect();
        let mut started: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for carry in marked().filter(|carry| !here_again.told(carry.said("address"))) {
            let names = started.entry(carry.said("starter")).or_default();
            names.push(carry.said("address"));
        }
        let after = here_again.said(&self.machine, to);
        for (starter, names) in started {
            let names: Vec<String> = (names.iter())
                .map(|name| name.escape_debug().to_string())
                .collect();
            let carry = (quest, names.join(", "));
            let carry = (carry.0, carry.1.as_str(), to);
            self.tell_starter(starter, carry, (told[0], &heard), failed, ("", &after));
        }
    }

    /// Tells `starter`, where it could be a cell's address and is none
    /// of `heard`, that the carry of `names`, which it started, to
    /// `to`, which `by` ordered, `failed`, as a finding, between the
    /// words `before` and `after`. The log says where it can't be
    /// told, with `names` as its callers hand them, escaped.
    pub(in crate::node) fn tell_starter(
        &self,
        starter: &str,
        (quest, names, to): (&str, &str, &str),
        (by, heard): (Option<&str>, &[&str]),
        failed: Option<&(String, String)>,
        (before, after): (&str, &str),
    ) {
        let told = (heard.iter()).any(|one| one.eq_ignore_ascii_case(starter));
        if told || !forage::is_address(starter) {
            return;
        }
        let by = self.ordered_said(by);
        let mut said = before.to_owned();
        let carry = self.told_of((quest, names, to));
        said.push_str(&crate::carry::starter_said(carry, &by, failed));
        said.push_str(after);
        if let Err(error) = self.tell_found(starter, said) {
            said!(
                "{} can't be told that a carry of {names}, which it started, failed: {error}",
                starter.escape_debug()
            );
        }
    }

    /// The address of the cell that orchestrates `quest`, as that
    /// cell's session claimed to this node and this node's record of
    /// orchestrations keeps it (`carry::chain`): the claim as it was
    /// last kept, read as it stands, with no lapse followed, so the
    /// address of a session that has ended since is answered until
    /// another claims the quest. None where no cell claimed it, as of
    /// a quest the person alone heads or one whose orchestrator's
    /// session told another machine's node.
    ///
    /// # Errors
    ///
    /// Where the record can't be read.
    pub(in crate::node) fn orchestrator_of(&self, quest: &str) -> io::Result<Option<String>> {
        let record = chain::Orchestrations::read(&self.orchestrations)?;
        let claimed = (record.sessions.into_values()).find(|claim| claim.quests.contains(quest));
        Ok(claimed.map(|claim| claim.address))
    }
}
