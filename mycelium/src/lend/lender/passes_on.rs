//! The tokens a worker passes on to a machine beside it: those its own
//! lender fed it, each as it was fed, so a machine just started holds
//! them as its nearest link comes up rather than as its lender's does.
//!
//! The lender says, beside the tokens it feeds a worker, which machines
//! it would feed ([`WouldFeed`]): the prefixes its lend file lends by,
//! and the names nothing is passed on to, cut off or named whole. A
//! worker passes on only what its lender's own hand carried, only to a
//! name its lender would feed, and only while that hand is no older
//! than [`PASSES_ON_WITHIN`]; what a machine beside passed on to it is
//! never passed on again, so a loan is never lent on. A worker takes
//! what a machine beside passes on only until its own lender's first
//! hand since its node started, which then alone says what it holds.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::time::Instant;

use crate::lend::Fed;

use super::named::Whom;
use super::{EVERY, Lender, Source, cuts, lend_of, unparsed_as};

/// How old a lender's last hand may be for a worker to pass on what it
/// carried: two of the paces a lender hands at, so one hand lost leaves
/// it passing on, and a worker whose lender fell silent stops.
pub const PASSES_ON_WITHIN: Duration = Duration::from_secs(2 * crate::link::hands::EVERY.as_secs());

/// The machines a lender would feed, as it says them to a worker.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WouldFeed {
    /// Each prefix one lend of its file lends by.
    pub prefix: Vec<String>,
    /// Each prefix more than one lend says, whose machines none feeds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_prefix: Vec<String>,
    /// Each machine nothing is passed on to: one cut off, `*` where every
    /// machine is, and one a lend names whole, which its lender alone
    /// feeds, since only it knows whether a make of its own booked the
    /// name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cut: Vec<String>,
}

impl WouldFeed {
    /// Whether the lender that said this would feed `machine`: it is
    /// not among those passed nothing on, and the longest prefix that
    /// starts its name is one lend's alone, as a lend file names a
    /// machine's own lend.
    #[must_use]
    pub fn feeds(&self, machine: &str) -> bool {
        if self.cut.iter().any(|cut| cut == machine || cut == EVERY) {
            return false;
        }
        let longest = |prefixes: &[String]| {
            let starts = prefixes
                .iter()
                .filter(|prefix| machine.starts_with(prefix.as_str()));
            starts.map(String::len).max()
        };
        match (longest(&self.prefix), longest(&self.not_prefix)) {
            (Some(fed), Some(unfed)) => fed > unfed,
            (Some(_), None) => true,
            (None, _) => false,
        }
    }
}

/// What a lender handed its lend keeps of passing on.
#[derive(Debug, Default)]
pub(super) struct Kept(Mutex<State>);

#[derive(Debug, Default)]
struct State {
    /// What its lender's last hand fed it, the machines that lender
    /// would feed, and when the hand came; none once a hand fed nothing.
    fed: Option<(Vec<Fed>, Option<WouldFeed>, Instant)>,
    /// Whether its lender handed it anything since this node started.
    heard: bool,
    /// The names of the tokens machines beside it passed on to it.
    beside: BTreeSet<String>,
    /// Why what its lender would feed was last unread, said once.
    unread: Option<String>,
}

impl Lender {
    /// What this lender, reading a lend file and feeding its workers,
    /// says of the machines it would feed, read now: none where it
    /// feeds nothing or its lend file can't be read, so nothing is
    /// passed on. Cuts that can't be read cut every machine off, as they do
    /// here.
    #[must_use]
    pub fn would_feed(&self) -> Option<serde_json::Value> {
        let Source::File(file, declarers) = &self.source else {
            return None;
        };
        self.feeds.as_ref()?;
        let (_, written) = lend_of(file, declarers).ok()?;
        let mut said: BTreeMap<&str, usize> = BTreeMap::new();
        let mut not = BTreeSet::new();
        for vm in &written.vms {
            match &vm.whom {
                Whom::Prefix(prefix) => *said.entry(prefix).or_default() += 1,
                Whom::Name(name) => drop(not.insert(name.clone())),
            }
        }
        for folder in std::iter::once(&self.folder).chain(&self.cut_beside) {
            match cuts(folder) {
                Ok(cut) => not.extend(cut),
                Err(_) => drop(not.insert(EVERY.to_owned())),
            }
        }
        let of = |lends: fn(usize) -> bool| {
            let prefixes = said.iter().filter(|(_, count)| lends(**count));
            prefixes.map(|(prefix, _)| (*prefix).to_owned()).collect()
        };
        let on = WouldFeed {
            prefix: of(|lends| lends == 1),
            not_prefix: of(|lends| lends > 1),
            cut: not.into_iter().collect(),
        };
        serde_json::to_value(on).ok()
    }

    /// Keeps what its lender's hand `fed` this machine and `said` of
    /// the machines it would feed, in place of what the last hand
    /// carried, for passing on ([`Self::passes_on`]). What is said
    /// that can't be read whole is kept as nothing said, the log saying
    /// why once a change, never what it held. It answers the names of
    /// the tokens machines beside this one passed on that this hand
    /// carries none of, which its taker takes away: from this hand on
    /// its lender alone says what this machine holds.
    pub fn fed_by_its_lender(&self, fed: &[Fed], said: Option<&serde_json::Value>) -> Vec<String> {
        let mut state = self
            .passes_on
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let on = match said.map(WouldFeed::deserialize) {
            Some(Ok(on)) => {
                state.unread = None;
                Some(on)
            }
            Some(Err(error)) => {
                let why = unparsed_as(&error, "the machines it would feed");
                if state.unread.as_ref() != Some(&why) {
                    said!(
                        "mycelium: what {} says it would feed couldn't be read, so this \
                         machine passes nothing on to the machines beside it: {why}",
                        self.from()
                    );
                }
                state.unread = Some(why);
                None
            }
            None => None,
        };
        state.fed = (!fed.is_empty()).then(|| (fed.to_vec(), on, Instant::now()));
        state.heard = true;
        let passed_on = std::mem::take(&mut state.beside);
        let ended = passed_on.into_iter();
        ended
            .filter(|name| fed.iter().all(|one| one.name != *name))
            .collect()
    }

    /// The tokens this machine passes on to `machine`, a machine beside
    /// it, at `now` in seconds since the epoch: each its lender's last
    /// hand carried that still stands, unchanged, where that lender
    /// said it would feed `machine`, its hand is no older than
    /// [`PASSES_ON_WITHIN`] and this machine's own cuts don't cut
    /// `machine` off; none otherwise.
    #[must_use]
    pub fn passes_on(&self, machine: &str, now: i64) -> Vec<Fed> {
        let state = self
            .passes_on
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some((fed, Some(on), at)) = &state.fed else {
            return Vec::new();
        };
        if at.elapsed() > PASSES_ON_WITHIN
            || !on.feeds(machine)
            || self.cut_off_why(machine).is_some()
        {
            return Vec::new();
        }
        fed.iter().filter(|one| one.until > now).cloned().collect()
    }

    /// Whether this machine takes the tokens a machine beside it
    /// passed on, `fed`, and where it does, whether any is of a name
    /// none passed on before: it takes them only until its own lender's first
    /// hand since this node started. Their names are kept, so that
    /// hand ends each it carries none of ([`Self::fed_by_its_lender`]);
    /// the tokens are never kept for passing on.
    pub fn takes_passed_on(&self, fed: &[Fed]) -> Option<bool> {
        let mut state = self
            .passes_on
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if state.heard {
            return None;
        }
        let before = state.beside.len();
        state.beside.extend(fed.iter().map(|one| one.name.clone()));
        Some(state.beside.len() > before)
    }
}
