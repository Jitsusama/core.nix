//! A desk that holds changes and has no cell to be fed them: what
//! its node asks a cell started for, at most once in ten minutes a
//! desk, and what counts as fed once a session of that start is
//! present.

use std::collections::BTreeSet;

use jiff::Timestamp;

use super::ground::holding;
use super::{Claimant, Desked, Fed, Feeder, Ground, Item, Named, Reason};
use crate::stimuli::{Desk, QUIET_FOR};

/// A desk no cell sits at, neither running in reach nor parked where
/// its node can wake it, and the changes it holds that no cell was
/// said: what its node asks one cell started for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unstaffed {
    /// The desk's quest, which the cell started works.
    pub quest: String,
    /// The feeding its cell is started by, said as a start to a cell
    /// on another machine is: of the change held longest, naming
    /// each other change held beside it, since no line but this one
    /// says them.
    pub feeding: Desked,
    /// Every change held for the start, the feeding's own first.
    pub held: Vec<Item>,
}

/// A change a desk with no cell holds, on its ground, and the quest
/// that claims it with no live cell here, where one does.
type Held = (Item, Ground, Option<String>);

impl Feeder {
    /// Whether `cell`'s turn may be started at `now`: none was within
    /// the [`QUIET_FOR`] before it. A start kept as ahead of the clock,
    /// as one is once the clock is set back, holds nothing off, since
    /// it would for as long as the clock was moved and then some. A
    /// desk with no cell is held to the same ten minutes by its
    /// quest, the start asked for it standing in for a cell's turn.
    pub(in crate::feed) fn start_due(&self, cell: &str, now: Timestamp) -> bool {
        self.started
            .get(cell)
            .is_none_or(|at| !(0..QUIET_FOR).contains(&(now.as_second() - at.as_second())))
    }

    /// The desks, by quest, that this feeder asked a cell started for
    /// within the [`QUIET_FOR`] before `now`: none is asked for again
    /// meanwhile, by this source or another.
    pub fn asked_lately(&self, now: Timestamp) -> impl Iterator<Item = &str> {
        (self.started.keys())
            .filter(move |quest| crate::forage::is_quest_id(quest) && !self.start_due(quest, now))
            .map(String::as_str)
    }

    /// The desks, by quest, whose start this feeder asked for and
    /// hasn't heard answered at `now`: a cell that comes to sit at
    /// one meanwhile is fed nothing until the answer says whether it
    /// is that start's, and so was told all of it already. An
    /// answer that never came is waited for no longer than the ten
    /// minutes its desk is held to.
    pub fn asking(&self, now: Timestamp) -> impl Iterator<Item = &str> {
        (self.asking.iter())
            .filter(move |quest| !self.start_due(quest, now))
            .map(String::as_str)
    }

    /// The `desks` saying `starts` that hold some of `items` and have
    /// no cell among `claimants` that a feeding reaches
    /// ([`Feeder::reach`]), each with what it holds, and each taken as
    /// asked for at `now`. A desk holds here only what no live cell
    /// claims and this feeder has said to no cell while it stands,
    /// so a cell that was fed a change and ended has none started in
    /// its place for that change, and a link that drops has no cell
    /// started for what the cell beyond it was told. A desk among
    /// `held_off`, asked for lately by any source, is passed over,
    /// and each found here joins them, so two sources that name one
    /// desk's changes in one pass ask one start.
    pub fn unstaffed(
        &mut self,
        items: &[Item],
        desks: &[Desk],
        claimants: &[Claimant],
        realm: &str,
        now: Timestamp,
        held_off: &mut BTreeSet<String>,
    ) -> Vec<Unstaffed> {
        let mut found: Vec<(&Desk, Vec<Held>)> = Vec::new();
        for item in items {
            let said = |(_, named, reason): &(String, Named, Reason)| {
                *named == item.named() && *reason == item.reason()
            };
            if claimants.iter().any(|each| each.claims(item, realm)) || self.said.iter().any(said) {
                continue;
            }
            let claimed_by = (claimants.iter())
                .filter(|each| each.quest_claims(item, realm))
                .map(|each| &each.quest)
                .filter(|quest| crate::forage::is_quest_id(quest))
                .min();
            for (desk, ground) in holding(desks, item) {
                if !desk.starts()
                    || held_off.contains(desk.quest())
                    || !self.reach(claimants, desk.quest(), realm).is_empty()
                {
                    continue;
                }
                let held = (item.clone(), ground, claimed_by.cloned());
                match found
                    .iter_mut()
                    .find(|(one, _)| one.quest() == desk.quest())
                {
                    // Two desks of one quest hold a change once.
                    Some((_, all)) if all.iter().any(|(one, ..)| one == item) => {}
                    Some((_, all)) => all.push(held),
                    None => found.push((desk, vec![held])),
                }
            }
        }
        (found.into_iter())
            .map(|(desk, held)| {
                self.started.insert(desk.quest().to_owned(), now);
                self.asking.insert(desk.quest().to_owned());
                held_off.insert(desk.quest().to_owned());
                Unstaffed::of(desk, held, now)
            })
            .collect()
    }

    /// Takes the start asked for the desk of `quest` as answered at
    /// `now`. Where a session of it is present as `cell`, each of
    /// `held`, which its first words named, counts as fed to that
    /// cell while it stands, kept and served as any desk's feeding
    /// is: whether what is served moved. Where none is, nothing
    /// counts as fed, and the desk is asked for again once its ten
    /// minutes are over.
    pub fn desk_answered(
        &mut self,
        quest: &str,
        cell: Option<&str>,
        held: &[Item],
        now: Timestamp,
    ) -> bool {
        self.asking.remove(quest);
        let Some(cell) = cell else {
            return false;
        };
        for item in held {
            let said = (cell.to_owned(), item.named(), item.reason());
            self.desked.insert(said.clone(), item.since());
            self.said.insert(said);
            self.lately.push(Fed {
                cell: cell.to_owned(),
                item: item.clone(),
                at: now,
            });
        }
        !held.is_empty()
    }
}

impl Unstaffed {
    /// What `desk` holds, `held` in the order read, as its node asks
    /// a cell started for it at `now`: the feeding is of the change
    /// first read longest ago, the first read of several read
    /// together, so a start asked again for what still stands is of
    /// the same change.
    fn of(desk: &Desk, mut held: Vec<Held>, now: Timestamp) -> Self {
        let first = (held.iter().enumerate())
            .min_by_key(|(at, (item, ..))| (item.since(), *at))
            .map_or(0, |(at, _)| at);
        let (item, ground, claimed_by) = held.remove(first);
        let beside = (held.iter())
            .map(|(item, ..)| item.named().claim())
            .collect();
        let quest = desk.quest().to_owned();
        let mut all = vec![item.clone()];
        all.extend(held.into_iter().map(|(item, ..)| item));
        Self {
            feeding: Desked {
                fed: Fed {
                    cell: quest.clone(),
                    item,
                    at: now,
                },
                session: String::new(),
                afar: true,
                claimed_by,
                ground,
                starts: true,
                beside,
            },
            quest,
            held: all,
        }
    }
}
