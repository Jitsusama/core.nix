//! The runs machines say they hold for placing on others, summed
//! for a reading's pack: what the machines weighed are wanted for
//! beyond what they carry. A run a machine holds so is bound to no
//! door, so its cores are counted whole beside the cores taken
//! wherever one fewer is weighed. They ask for one more only once
//! a run has waited [`WAITED_LONG`]: a burst the next pass places
//! starts no machine. A placer whose list is short of
//! [`ASKS_AT_ONCE`] machines or more has counted already that the
//! next pass places none of it, so what it lacks is asked for at
//! once, whatever the cores say ([`Unplaced::at_once`]).
//!
//! It is what machines say: one silent, or on a build that says no
//! such thing, counts as none, so the sum is a floor. A machine that
//! is stopped, or out of reach for more than a look, counts as none
//! too. Those whose words made the sum are named beside it, so a
//! reader tells whose word moved a verdict.
//! Their cores raise how many machines more a reading says only
//! where one of them says what its placer's list is short of: a
//! word that names no list asks for one more and no number, and
//! one whose list is short of no machine asks for none. One
//! whose word is older than
//! [`STALE_AFTER`] is still summed, and the sum says it is stale:
//! what it held may have grown since, so one fewer isn't said on it.
//! Nor is one fewer said while a run has waited [`WAITED_LONG`] or
//! longer, whatever the cores say: the machines there are haven't
//! taken it. A watch spares one fewer through the readings after
//! either, and after a reading in which none says it any more
//! ([`LastSaid`]), as where the program that said it has stopped.

use serde::{Deserialize, Serialize};

use std::collections::BTreeSet;

use super::{Pack, may_fill};
use crate::facts::{Machine, RunsListed};

/// How far from now, in seconds either way, a machine's word of what
/// it holds unplaced may be said and one fewer still stand on it:
/// ten minutes.
pub const STALE_AFTER: i64 = 600;

/// How long, in seconds, the run held longest may have waited with
/// one fewer still said, and from when what is held asks for one
/// more: a quarter of an hour.
pub const WAITED_LONG: u64 = 900;

/// How many machines the placers' lists must be short of for what
/// they lack to be asked for at once: two. One short is a run or
/// two the next pass may place, and waits as any held run does.
pub const ASKS_AT_ONCE: u32 = 2;

/// The most machines a reading says are wanted at once: past it the
/// number says only that a great many are.
const MOST: u32 = 64;

/// What the machines of a reading say they hold unplaced, summed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Unplaced {
    /// How many runs they hold so.
    pub runs: u32,
    /// The cores of those runs.
    pub cores: u32,
    /// How long the one held longest has waited, in seconds.
    pub longest_seconds: u64,
    /// That one of them said it longer ago than may be gone by
    /// ([`STALE_AFTER`]), or at no time this build reads.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stale: bool,
    /// How many machines more their placers' own counts say their
    /// runs need than they list, summed over those that say it:
    /// none where none does. What a reading says of machines more
    /// is held to it ([`more`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machines_short: Option<u32>,
    /// How many machines the placers' lists name, over the lists
    /// said by machines a link reaches: none where none says one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed: Option<u32>,
    /// The machines whose words made the sum, in the order read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub said_by: Vec<String>,
}

impl Unplaced {
    /// Whether one fewer isn't said beside this, whatever fits: it
    /// is stale, or a run has waited [`WAITED_LONG`] or longer.
    pub(super) fn holds_off(&self) -> bool {
        self.stale || self.longest_seconds >= WAITED_LONG
    }

    /// The cores `held` wants beside those taken: none of none.
    pub(super) fn wanted(held: Option<&Self>) -> f64 {
        held.map_or(0.0, |held| f64::from(held.cores))
    }

    /// Those of them that ask for one more: all, once a run has
    /// waited [`WAITED_LONG`], and none before. None either where
    /// their placers say their lists are short of no machine: what
    /// waits then waits on something a machine more wouldn't give,
    /// as a run that names one machine does.
    pub(in crate::balance) fn asking(held: Option<&Self>) -> f64 {
        let asks =
            |held: &&Self| held.longest_seconds >= WAITED_LONG && held.machines_short != Some(0);
        Self::wanted(held.filter(asks))
    }

    /// Whether what the placers' lists lack is asked for at once:
    /// they are short of [`ASKS_AT_ONCE`] machines or more by a word
    /// that isn't stale, and a machine a link reaches says a list,
    /// so a node that starts machines can tell which its placer has
    /// taken up. Where none says a list the word asks as it did.
    pub fn at_once(&self) -> bool {
        let short = self
            .machines_short
            .is_some_and(|short| short >= ASKS_AT_ONCE);
        short && !self.stale && self.listed.is_some()
    }

    /// Whether `taken` cores, with those of `held` that ask for one
    /// more, are past the `most` that may be filled, or what its
    /// placers' lists lack is asked for at once.
    pub(super) fn short(held: Option<&Self>, taken: f64, most: f64) -> bool {
        held.is_some_and(Self::at_once) || taken + Self::asking(held) > most
    }
}

/// What those of `machines` that are counted say as of `now` that they
/// hold unplaced, summed, whether they are weighed or not: a machine
/// that places runs need cost nothing, and one out of reach for a
/// look is counted by the last it said ([`super::reached::counted`]).
/// None where none says it.
pub(super) fn read(machines: &[Machine], now: jiff::Timestamp) -> Option<Unplaced> {
    let counted = |one: &&Machine| super::reached::counted(one, now);
    let said = machines.iter().filter(counted);
    let mut said = said
        .filter_map(|one| Some((&one.name, one.unplaced.as_deref()?)))
        .peekable();
    said.peek()?;
    let mut lists = RunsListed::reached(machines).peekable();
    let listed = lists.peek().is_some().then(|| {
        let names: BTreeSet<&String> = lists.flat_map(|list| &list.machines).collect();
        u32::try_from(names.len()).unwrap_or(u32::MAX)
    });
    let held = Unplaced {
        listed,
        ..Unplaced::default()
    };
    Some(said.fold(held, |mut sum, (name, one)| {
        let at = one.said_at.parse::<jiff::Timestamp>().ok();
        let fresh = at.is_some_and(|at| now.duration_since(at).as_secs().abs() <= STALE_AFTER);
        let short = [sum.machines_short, one.machines_short];
        sum.machines_short = short.into_iter().flatten().reduce(u32::saturating_add);
        sum.runs = sum.runs.saturating_add(one.runs);
        sum.cores = sum.cores.saturating_add(one.cores);
        sum.longest_seconds = sum.longest_seconds.max(one.longest_seconds);
        sum.stale |= !fresh;
        sum.said_by.push(name.clone());
        sum
    }))
}

/// How many machines more would carry the cores taken `over` what
/// those weighed may fill, each with as many `cores` as the largest
/// of them: a machine more adds the share of its own that work may
/// fill ([`may_fill`]), the two largest staying set aside. One at
/// the least, as where none has space and no core is short. Those
/// of `held` that ask for one more count with them only where
/// `held` says what their placers' lists are short of
/// ([`Unplaced::machines_short`]), and then never past it, so a
/// reading and the count that starts machines say one number, which
/// may be none: cores a word says of no list raise it by none.
/// Where what the lists lack is asked for at once
/// ([`Unplaced::at_once`]) the number is what they are short of,
/// whatever the cores come to: the placer's count is of machines.
pub(super) fn more(held: Option<&Unplaced>, over: f64, cores: impl Iterator<Item = u32>) -> usize {
    let listed = held.and_then(|held| held.machines_short);
    if let Some(short) = listed.filter(|_| held.is_some_and(Unplaced::at_once)) {
        return usize::try_from(short.min(MOST)).unwrap_or(usize::MAX);
    }
    let short_by = over + listed.map_or(0.0, |_| Unplaced::asking(held));
    let each = may_fill(cores.max().unwrap_or(0));
    let enough = |many: &u32| f64::from(*many) * each >= short_by;
    let many = (1..MOST).find(enough).unwrap_or(MOST);
    let many = listed.map_or(many, |short| many.min(short));
    usize::try_from(many).unwrap_or(usize::MAX)
}

/// When a watch's readings last said what machines hold unplaced.
#[derive(Debug, Default)]
pub(super) struct LastSaid(Option<jiff::Timestamp>);

impl LastSaid {
    /// Takes in what `pack`, read `at`, says is held unplaced,
    /// answering two things of one fewer. First, whether this
    /// reading holds it off ([`Unplaced::holds_off`]), which a watch
    /// keeps with the reading. Second, whether it says nothing held
    /// where a reading in the `last` seconds before it did: the one
    /// that said it has gone quiet, and what it held is unknown
    /// until as long has passed.
    pub(super) fn take(
        &mut self,
        pack: Option<&Pack>,
        at: jiff::Timestamp,
        last: i64,
    ) -> (bool, bool) {
        if let Some(held) = pack.and_then(|pack| pack.unplaced.as_ref()) {
            self.0 = Some(at);
            return (held.holds_off(), false);
        }
        let lately = |then: jiff::Timestamp| (0..last).contains(&at.duration_since(then).as_secs());
        (false, self.0.is_some_and(lately))
    }
}
