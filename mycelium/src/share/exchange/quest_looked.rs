//! A look's walk of one shared quest, and what the look gathers of
//! each as it goes.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use super::{Exchange, Ledger, Ledgers, Made, README, Say, Scanned, Told};
use super::{clones_from, holds_of, scans_for};

/// What a look has gathered of the quests it has looked at so far
/// ([`Exchange::looks_at_quest`]), which it says and keeps once it
/// stands.
#[derive(Default)]
pub(super) struct Gathered {
    /// What it tells of each quest it says.
    pub(super) shares: BTreeMap<String, Told>,
    /// What it says is held of them.
    pub(super) holds: Vec<Say>,
    /// The quests whose whole record it carries, not the README alone.
    pub(super) whole: BTreeSet<String>,
    /// The quests it passed over: those above, as they are withheld,
    /// and one ended here that is shared again for another machine.
    pub(super) passed_over: BTreeSet<String>,
}

impl Exchange {
    /// Looks at quest `id`, one this look serves, as
    /// [`Self::look_quests`] looks at each: it stops one that has
    /// ended, unless a carry on a machine's own word holds that off
    /// ([`Places::carried_on_a_word`]), or is spent, which only a
    /// look that has to `decide` it asks, passes over one withheld
    /// or shared again for another machine's sake
    /// ([`Self::ends_for_another`]), and of any other walks what
    /// changed and gathers in `look` what is said of it.
    ///
    /// [`Places::carried_on_a_word`]: super::Places::carried_on_a_word
    pub(super) fn looks_at_quest(
        &mut self,
        ledgers: &Ledgers,
        id: String,
        decide: bool,
        look: &mut Gathered,
    ) -> io::Result<()> {
        let ended = self.ended_as_looked(&id);
        if ended && self.has_ended_at_other(&id) && !self.places.carried_on_a_word(&id) {
            if self.ends_for_another(ledgers, &id) {
                look.passed_over.insert(id);
                return Ok(());
            }
            if self.stops_ended(ledgers, &id)? {
                return Ok(());
            }
        }
        if decide && self.spent_here(ledgers, &id)? {
            let why = "was shared for the hyphae under it, and none is shared now";
            self.stop(ledgers, &id, why)?;
            return Ok(());
        }
        self.hears_again(&id);
        // Looked at without holding it, since most looks change
        // nothing, and held only when the look must write it.
        let looked = ledgers.look(&id)?;
        if !looked.above && self.ends_stopped(ledgers, &id)? {
            return Ok(());
        }
        if self.withholds(&id, &looked) {
            look.passed_over.insert(id);
            return Ok(());
        }
        let looked = if !ended && looked.ended_by.is_some() {
            self.lives_again(ledgers, &id)?
        } else {
            looked
        };
        let looked = self.waits_no_longer(ledgers, &id, looked)?;
        // A quest newly said, or whose whole record this link carries
        // now where it carried only its README, or the other way, is
        // walked and said whole. So is one said ended and live again:
        // the other end may have stopped sharing it meanwhile, and
        // takes it up again only from what this Holds names.
        let carried = self.quest_as(&id, &looked, ended);
        // A file laid before a folder's group was given its bits is
        // given them as a link first says the file's quest: here,
        // with neither the quest's lock nor its ledger held. What
        // the walk gave, left or failed at is said, never dropped.
        if !self.told.contains_key(&id) {
            let walked = carried.give_group();
            for found in walked.links_said(&id).into_iter().chain(walked.said(&id)) {
                said!("{found}");
            }
        }
        let reopened = self.told.get(&id).is_some_and(|told| told.ended && !ended);
        // A worker beside this one is told a quest's scratch only
        // while it is given the quest, as a carry gives it. Told
        // none at the last look and some at this, it is said the
        // quest whole: a look before the gift finds what stands in
        // the handover and keeps it back, and a look says a file
        // again only where it changed.
        let handed = !self.sibling() || self.places.given(&self.other, &id);
        let untold = |told: &Told| told.folders.is_empty() && !looked.scratch.is_empty();
        let given_since = self.sibling() && handed && self.told.get(&id).is_some_and(untold);
        let anew = !self.told.contains_key(&id)
            || reopened
            || given_since
            || self.whole.contains(&id) == carried.readme_alone;
        let (walk, record, due) = self.walks(&id, &looked);
        let record = record || anew;
        // A record waiting to move aside is none of the shared quest's,
        // so only its scratch is walked.
        let quest = carried.clone().walking(&walk).record_waits(looked.aside);
        // A quest nothing was heard to change in isn't walked, so an
        // idle look reads no file's size and time. Nor is one walked
        // for a folder found to be itself a clone, which a look is
        // told to walk each time where no watch holds it: the clone
        // is read here, the ledger unheld ([`scans_for`]).
        let found = quest.clones()?;
        let scans = record || walk.iter().any(|folder| scans_for(&looked, &found, folder));
        let writes = scans || *looked.clones != clones_from(&looked, &walk, &found);
        let held = if writes {
            let shape = |ledger: &Ledger| {
                let quest = self.quest(&id, ledger).walking(&walk);
                quest.record_waits(ledger.aside)
            };
            Self::scan_held(ledgers, &id, shape, &self.machine, scans, &walk)?
        } else {
            Some(Scanned::of_none(looked))
        };
        // Stopped since the look, so it is left out as a quest stopped
        // before it would be.
        let Some(held) = held else {
            self.unlooked.remove(&id);
            return Ok(());
        };
        self.passes_over(&id, &carried, &walk, due, held.unread);
        let (ledger, scanned) = (held.ledger, held.changed);
        if !carried.readme_alone {
            look.whole.insert(id.clone());
        }
        let mut changed: BTreeSet<String> = scanned.into_iter().collect();
        let ledger = self.entered_ahead(ledgers, &id, ledger, &mut changed)?;
        changed.extend(self.unsaid.remove(&id).unwrap_or_default());
        changed.extend(self.moved_since_looked(&id, &ledger));
        changed.extend(self.ahead_bound_since(&id));
        self.looked_to_the_end(&id, &changed);
        self.above_again |= changed.contains(README);
        // The machine that keeps copies is said the quest anew as
        // its README changes, so what stayed home for the README's
        // word, or for what the README held, is said once it may be.
        let all = anew || (self.untaken.keeper.is_some() && changed.contains(README));
        let mut files = self.files_said(&id, &ledger, (!all).then_some(&changed), &carried);
        // What a worker beside this one wrote is said on by it alone.
        if self.made == Made::ByTheOther && !ledger.read.is_empty() {
            files.retain(|key, _| !self.relayed(&ledger, key));
        }
        if anew {
            self.awaits(&id, &ledger, &files);
        }
        if !files.is_empty() || anew {
            look.holds.extend(holds_of(&id, files));
        }
        let reads = self.worker && !self.sent_whole(&id);
        // The machine that keeps copies is told no folder of a
        // quest's scratch, as an end sent its README alone isn't.
        let bare = carried.readme_alone || self.untaken.keeper.is_some() || !handed;
        let says = self.says_of(&ledger, (bare, reads), ended);
        look.shares.insert(id, says);
        Ok(())
    }
}

/// What a look says of the quests `shares` holds, as told, and of
/// the quests in `reached`, which the other end reaches and isn't
/// served: the machines given each. With them it names `known`, the
/// quests the other end named that this machine knows and never
/// gave it.
pub(super) fn shares_said(
    shares: &BTreeMap<String, Told>,
    reached: &BTreeMap<String, BTreeSet<String>>,
    known: BTreeSet<String>,
) -> Say {
    Say::Shares {
        quests: shares.keys().cloned().collect(),
        scratch: shares
            .iter()
            .filter(|(_, told)| !told.folders.is_empty())
            .map(|(id, told)| (id.clone(), told.folders.clone()))
            .collect(),
        clones: shares
            .iter()
            .filter(|(_, told)| !told.clones.is_empty())
            .map(|(id, told)| (id.clone(), told.clones.clone()))
            .collect(),
        ended: shares
            .iter()
            .filter(|(_, told)| told.ended)
            .map(|(id, _)| id.clone())
            .collect(),
        above: shares
            .iter()
            .filter(|(_, told)| told.above)
            .map(|(id, _)| id.clone())
            .collect(),
        given: shares
            .iter()
            .filter(|(_, told)| !told.given.is_empty())
            .map(|(id, told)| (id.clone(), told.given.clone()))
            .chain(
                reached
                    .iter()
                    .map(|(id, names)| (id.clone(), names.clone())),
            )
            .collect(),
        reaches: shares
            .iter()
            .filter(|(_, told)| !told.reaches.is_empty())
            .map(|(id, told)| (id.clone(), told.reaches.clone()))
            .collect(),
        known,
        writes: shares
            .iter()
            .filter(|(_, told)| !told.writes.is_empty())
            .map(|(id, told)| (id.clone(), told.writes.clone()))
            .collect(),
    }
}
