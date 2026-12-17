//! A quest that ended on this machine, which stopped sharing it,
//! while a machine of the person's own missed the end: what that
//! machine's word brings back of it, and how the end is sent after.
//!
//! The share of an ended quest stops at the word of any machine that
//! ended it too or names it no more, so a machine away then is never
//! sent the README that ended it. Linked again it names the quest
//! live with the README it had, which brings nothing back
//! ([`Exchange::brings_back`]). Where that README lacks a change the
//! one kept as the share stopped holds, this machine shares the quest
//! again, as ended, and its ledger names the machine it is shared
//! for ([`super::Ledger::ends_for`]): the README that ended it is
//! newer than that machine's, so it is taken there and never sent
//! back. Until
//! that machine has ended the quest too or names it no more, no other
//! link's look stops the share, and each passes it over. A link
//! shares [`OWED_AT_ONCE`] quests so at most, and the rest as those
//! stop. A worker that keeps a quest for its end alone is shared
//! it again by the same road ([`Exchange::frees_ends`]).

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use super::{Exchange, Ledgers, README, Standing, State, Theirs};

/// The most quests a link shares again at once for the end its other
/// end missed: each has its record read and said whole.
pub(super) const OWED_AT_ONCE: usize = 8;

/// What a link keeps of the quests ended here that its other end
/// names live.
#[derive(Default)]
pub(super) struct Ended {
    /// Those this link has said a Holds of the other end's brings no
    /// record back for ([`Exchange::take_up`]): of one said so, a
    /// Holds naming no README says no more.
    said: BTreeSet<String>,
    /// Those this link shared again for the end the other end missed,
    /// each until it is shared no longer.
    shared: BTreeSet<String>,
    /// Those it shares so once fewer than [`OWED_AT_ONCE`] are.
    pub(super) next: BTreeSet<String>,
    /// The quests the other end, a worker, last said it shares and
    /// didn't say ended there ([`Exchange::hears_live`]): none until
    /// it has said what it shares on this link.
    pub(super) live_there: Option<BTreeSet<String>>,
    /// The quests the other end, a worker, keeps for their end alone
    /// and still writes ([`Exchange::frees_ends`]), as this link's
    /// last whole look found them.
    pub(super) writes: BTreeSet<String>,
    /// Those the other end keeps so that couldn't be taken back from
    /// it, which the log said once on this link.
    pub(super) stuck: BTreeSet<String>,
}

impl Exchange {
    /// Whether taking up quest `id`, ended here and shared here no
    /// longer, brings a record back for the one it moves aside: the
    /// other end's last Shares names it live, as one reopened there is,
    /// and what it holds of it, `files`, has a README whose changes are
    /// not this machine's alone. Anything less would move the ended
    /// record aside for nothing, or for an older one: what the other
    /// end said before it stopped too, a link's Holds heard before its
    /// first Shares, an end whose own record was moved aside and so
    /// names the quest live with nothing of it to give, or one that
    /// never heard of the end and holds only a README this machine
    /// wrote, so no newer than the one that ended here, as a laptop
    /// away while a quest ends does; or one another machine once
    /// changed that holds no change the README this machine stopped
    /// sharing lacked ([`Ledgers::stopped_at`]), as that laptop holds
    /// where it wrote to the quest before it left. A machine that held
    /// the end is held to no such version where every change its README
    /// counts is its own: its ledger began anew as it shared the quest
    /// again, so a README of another hash than the one that ended is
    /// one it changed since. One counting another machine's changes is
    /// a copy it took from a third, held to the version as any. What it
    /// lacks, it says.
    fn brings_back(&self, id: &str, files: &BTreeMap<String, State>) -> Result<(), &'static str> {
        let Some(theirs) = self.theirs.as_ref() else {
            return Err("has said nothing yet of what it shares");
        };
        if !theirs.quests.contains(id) {
            return Err("no longer shares it");
        }
        if theirs.ended.contains(id) {
            return Err("says it has ended there too");
        }
        let Some(readme) = files.get(README) else {
            return Err("says it is live in a Holds that names no README of it");
        };
        if readme.hash.is_none() {
            return Err("says it is live but holds no README of it");
        }
        if !readme.version.is_unchanged() && readme.version.of(&self.machine) == readme.version {
            return Err("holds only a README this machine wrote, none newer than its end");
        }
        let Some(stopped) = self.places.ledgers().stopped_at(id) else {
            return Ok(());
        };
        // Begun anew: every change it counts is that machine's own. One
        // counting another's is a copy it took, held to what was kept.
        let anew = readme.version.of(&self.other) == readme.version;
        if anew && stopped.held.contains(&self.other) && readme.hash != stopped.readme.hash {
            return Ok(());
        }
        match readme.version.against(&stopped.readme.version) {
            Standing::Older | Standing::Same => {
                Err("holds a README with no change the one that ended here lacks")
            }
            _ => Ok(()),
        }
    }

    /// Whether quest `id`, ended here and shared here no longer, stays
    /// as it is though the other end says it holds `files` of it: it
    /// does unless that brings a record back ([`Self::brings_back`]).
    /// One that stays is shared again, as ended, at this link's next
    /// look where the other end missed the end
    /// ([`Self::missed_the_end`]). Of any other the log is told why at
    /// the first Holds of it on this link and at each that names its
    /// README.
    pub(super) fn ended_stays(&mut self, id: &str, files: &BTreeMap<String, State>) -> bool {
        let Err(why) = self.brings_back(id, files) else {
            return false;
        };
        if self.missed_the_end(id, files) {
            self.ended.next.insert(id.to_owned());
            return true;
        }
        // A Holds naming no README is some of a quest said in
        // several, or of files changed since: where one of the
        // quest brought none back on this link before, that one
        // said why, so this says no more.
        let first = self.ended.said.insert(id.to_owned());
        if first || files.contains_key(README) {
            said!(
                "{id} has ended here, and {} {why}, so this machine's record of it \
                 stays where it is",
                self.other
            );
        }
        true
    }

    /// Whether the other end, which says it holds `files` of quest
    /// `id`, ended here and shared here no longer, missed its end: it
    /// names the quest live, with a README that lacks a change the one
    /// kept as this machine stopped sharing the quest holds
    /// ([`Ledgers::stopped_at`]). Never of a quest a person stopped
    /// sharing here, which only a share by name shares again, nor
    /// where nothing was kept, with nothing to tell the README is
    /// older by.
    fn missed_the_end(&self, id: &str, files: &BTreeMap<String, State>) -> bool {
        let ledgers = self.places.ledgers();
        let readme = files.get(README).filter(|readme| readme.hash.is_some());
        let (Some(readme), true) = (readme, self.names_live(id) && !ledgers.unshared(id)) else {
            return false;
        };
        let lacks = |kept: &State| readme.version.against(&kept.version) == Standing::Older;
        let kept = ledgers.stopped_at(id).map(|kept| kept.readme);
        kept.is_some_and(|kept| kept.hash.is_some() && lacks(&kept))
    }

    /// Whether the other end's last Shares names quest `id` and
    /// doesn't say it ended there.
    fn names_live(&self, id: &str) -> bool {
        let live = |theirs: &Theirs| theirs.quests.contains(id) && !theirs.ended.contains(id);
        self.theirs.as_ref().is_some_and(live)
    }

    /// Shares again, as ended, the quests whose end the other end
    /// missed ([`Self::ended_stays`]), as many as leave
    /// [`OWED_AT_ONCE`] shared so by this link: before a look, which
    /// then says each whole. One that can't be shared is said and not
    /// tried again until the other end says it holds it once more.
    /// No look need be whole for those that wait ([`Self::look`]): one
    /// is put among them only as a Holds is heard, after which the
    /// next look is whole, and what that look leaves waits on one
    /// shared so to be shared no longer, a ledger's going, which no
    /// look rests over.
    pub(super) fn shares_ended_again(&mut self) {
        self.frees_ends();
        if self.ended.next.is_empty() {
            return;
        }
        let ledgers = self.places.ledgers();
        self.ended.shared.retain(|id| ledgers.shares(id));
        while self.ended.shared.len() < OWED_AT_ONCE {
            let Some(id) = self.ended.next.pop_first() else {
                break;
            };
            match self.shares_as_ended(&ledgers, &id) {
                Ok(true) => {
                    self.ended.shared.insert(id);
                }
                Ok(false) => {}
                Err(error) => said!(
                    "{id} has ended here and {} names it live, but it couldn't be shared \
                     again for its end to cross: {error}",
                    self.other
                ),
            }
        }
    }

    /// Shares quest `id` again, as ended, for the other end, which
    /// missed its end, answering whether it did: its ledger starts
    /// from what was kept as its sharing stopped, as that of a quest
    /// reopened here does ([`Self::starts_again`]), and names the
    /// other end as the machine it is shared for. Judged again first,
    /// and under the ledger's hold: a quest live here again, shared
    /// since, stopped by a person since, or that the other end names
    /// live no longer is let be. Of a worker that keeps the quest for
    /// its end alone ([`Self::owes_worker_its_end`]) the log says so,
    /// with how many this link then shares so.
    fn shares_as_ended(&self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let worker = self.owes_worker_its_end(id);
        if !(worker || self.names_live(id)) || !self.places.ended(id) {
            return Ok(false);
        }
        let mut held = ledgers.hold(id)?;
        if ledgers.shares(id) || ledgers.unshared(id) {
            return Ok(false);
        }
        held.ledger.ends_for = Some(self.other.clone());
        self.starts_again(id, &mut held.ledger);
        held.keep()?;
        if worker {
            let so = self.ended.shared.len() + 1;
            said!("{}", super::ended_given::shared_for(id, &self.other, so));
            return Ok(true);
        }
        said!(
            "{id} has ended here, and {other} names it live with a README that lacks a \
             change the one that ended it holds, so it is shared again from here, as \
             ended, until {other} has taken that README: no other machine's word stops \
             the share meanwhile",
            other = self.other
        );
        Ok(true)
    }

    /// Whether quest `id`, ended here, is shared again for another
    /// machine than the other end ([`super::Ledger::ends_for`]),
    /// which missed its end: this link's look then passes it over, since
    /// the word of an end that names it no more would stop the share
    /// before that machine took the README that ended it.
    pub(super) fn ends_for_another(&self, ledgers: &Ledgers, id: &str) -> bool {
        let owed = ledgers.owes_end(id);
        owed.is_some_and(|owed| owed != self.other)
    }
}
