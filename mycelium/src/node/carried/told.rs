//! Who is told of a carry beside whoever ordered it: the cell that
//! started each of its sessions.

use std::collections::BTreeMap;

use super::super::{FailedHere, Shared};
use crate::carry::{Moved, ease, kept, settle};
use crate::forage;
use crate::store::Store;

impl<S: Store> Shared<S> {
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
    /// words that say it hears as the cell that started it. A session
    /// that asked its own carry is told at its own address, which it
    /// reads no more once closed, and a carry this node made to ease
    /// its machine was ordered by no address. What it gives: the cell
    /// that started the work hears that it stopped, and why, wherever
    /// that cell runs. The starter is the one the carry's own line
    /// keeps (`starter`, [`Self::starter_left`]): this node's reading
    /// of its book as the carry was kept, and no session's word, so
    /// no session chooses whom the node speaks to. It is who started
    /// the session and the node knows no more of it, so the words say
    /// it is told as that. Nothing where the line names none, as of a
    /// session the person started, nor where that cell is among
    /// `told`, the carry's orderer and the address its asker goes by,
    /// or is a session carried. The lines read are the ones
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
        let heard: Vec<&str> = (told.into_iter().flatten())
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
}
