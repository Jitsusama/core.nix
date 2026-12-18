//! Which machines the realm's placers list, as an armed node reads
//! them where a reading asks at once for what the lists lack, and
//! the brake on the starts so asked.
//!
//! A placer says how many machines its list is short of, and takes
//! a started machine up only once it lists it. Until then its word
//! stays as short as it was, so a machine started for that word
//! counts against what the next reading wants until a list names
//! it ([`Lists::name`]), not once it is weighed: one up and idle
//! is listed before another is started for the same lack.
//!
//! The brake is for a listing that takes no machine up: a placer
//! that lists none it didn't know, or a list this node can't read.
//! The machines the node started for the lists that no list names,
//! with those it is asking, may be one in [`UNLISTED_ONE_IN`] of
//! those listed, one at the least, and no more ([`Lists::spare`]).
//! Each is held against that until a list names it, and for an
//! hour at the most ([`super::needs::Asks::unlisted`]), in memory
//! alone. One a look stopped again is held all the same: let go as
//! it stops it would make way for the next, and the tenth would
//! stand idle for as long as the placers' word stayed short. So at
//! the worst a tenth of those listed are started in an hour for a
//! listing that takes none of them up.
//!
//! Over the brake stands what root's file lets: so many machines
//! standing started for the lists at a time, listed or not
//! ([`super::armed::LISTS`]). One counts from its asking until its
//! record reads stopped again ([`super::needs::Asks::standing`]),
//! in memory alone. A look whose reading asks at once starts none
//! itself, so every start for the lists is one of these and is
//! counted.
//!
//! The lists are those of the machines this node holds, its own
//! among them, each taken as a look takes it
//! ([`RunsListed::reached`]) and believed only as far as root's
//! file of placers lets ([`super::believes`]): a list of a machine
//! that file doesn't name is none, and a name the node holds no
//! machine of names none and counts as none listed.

use std::collections::BTreeSet;

use tokio::time::Instant;

use super::needs::Asks;
use crate::balance::Pack;
use crate::facts::{self, Readiness, RunsListed};

/// How many machines must be listed for each one that may stand
/// started and named by no list: ten, so a listing that takes none
/// up costs a tenth of what its placer counts on.
pub(super) const UNLISTED_ONE_IN: usize = 10;

/// What the placers' lists say as a reading asks at once for what
/// they lack.
#[derive(Debug)]
pub(super) struct Lists<'a> {
    /// The machines the lists taken name.
    named: BTreeSet<&'a str>,
    /// How many the reading says are listed.
    listed: usize,
    /// The machines this node holds, as it believes their records.
    others: &'a [facts::Machine],
}

/// How many more machines may be asked started for the lists, by
/// each of the two bounds on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Spare {
    /// By the brake: those that may yet stand named by no list.
    pub(super) unlisted: usize,
    /// By root's file: those that may yet stand started for the
    /// lists.
    pub(super) most: usize,
}

impl Spare {
    /// How many more may be asked: the lesser of the two.
    pub(super) fn least(self) -> usize {
        self.unlisted.min(self.most)
    }
}

impl<'a> Lists<'a> {
    /// The lists said among `others`, where `pack` asks at once for
    /// what they lack ([`crate::balance::Pack::unplaced`]): none
    /// where it doesn't, and a start is then asked as it ever was.
    pub(super) fn of(pack: Option<&Pack>, others: &'a [facts::Machine]) -> Option<Self> {
        let held = pack?.unplaced.as_ref().filter(|held| held.at_once())?;
        let each = |list: &'a RunsListed| list.machines.iter().map(String::as_str);
        let named = RunsListed::reached(others).flat_map(each).collect();
        let listed = held.listed.unwrap_or(0);
        let listed = usize::try_from(listed).unwrap_or(usize::MAX);
        Some(Self {
            named,
            listed,
            others,
        })
    }

    /// Whether `machine` reads stopped by the record this node holds
    /// of it, none where it holds none.
    fn stopped(&self, machine: &str) -> Option<bool> {
        let held = self.others.iter().find(|one| one.name == machine);
        held.map(|one| one.state == Readiness::Stopped)
    }

    /// Whether a list names `machine`.
    pub(super) fn name(&self, machine: &str) -> bool {
        self.named.contains(machine)
    }

    /// How many more machines may be asked started for the lists at
    /// `now`, by each bound. By the brake: one in
    /// [`UNLISTED_ONE_IN`] of those listed, one at the least, less
    /// those of `asks` held against them. By root's file: `most`,
    /// less those of `asks` that stand started for the lists
    /// ([`Asks::standing`]). Each is less one where a look's start
    /// is `settling`, which no list is known to name.
    pub(super) fn spare(&self, asks: &Asks, now: Instant, settling: bool, most: usize) -> Spare {
        let by_a_look = usize::from(settling);
        let unlisted = asks.unlisted(now, |one| self.name(one));
        let standing = asks.standing(now, |one| self.stopped(one));
        let may = self.listed.div_ceil(UNLISTED_ONE_IN).max(1);
        Spare {
            unlisted: may.saturating_sub(unlisted.saturating_add(by_a_look)),
            most: most.saturating_sub(standing.saturating_add(by_a_look)),
        }
    }
}
