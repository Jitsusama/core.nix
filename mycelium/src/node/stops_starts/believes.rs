//! What an armed node believes of what the machines say, which is
//! no further than root's files and its own records bear out: a
//! placer's list, how many machines a placer's list lacks, and a
//! boot.
//!
//! Each is a word of a machine's record that no root wrote, and
//! each moves paid machines. A list keeps the machines it names
//! from a stop ([`super::passes`]), lets a machine started for the
//! lists go as listed and sizes how many may be started
//! ([`super::listing`]); what a list lacks has machines started at
//! once ([`crate::balance::Unplaced::at_once`]); and a machine that
//! says it booted lately is passed by a look. So the node reads
//! the machines as it believes them ([`Believes::read`]), and
//! every reader of those three, a look's passes, its reading and
//! the readings between two looks, reads them so:
//!
//! - A list is believed only of a machine root's file names a
//!   placer's ([`super::listed_by`]), the node's own among them,
//!   which says its list as any machine does. Of another machine it
//!   is no word at all.
//! - Of a list believed, only the names root's arming file or the
//!   node's book of makes holds are, in the order said, and no more
//!   of them than the placer's line lets: a name that is no machine
//!   of the node's keeps nothing, counts as none listed and takes no
//!   machine's place. A list lets a machine go only where that
//!   machine is one of those.
//! - How many machines a list lacks is believed only of a placer's
//!   machine. Another's count is believed where it is nought, which
//!   asks for nothing, and else is no count: its runs ask for one
//!   more as runs that name no list do, and never at once.
//! - A boot is believed only of a machine the node itself read
//!   stopped, on its provider's word, within [`BORNE_WITHIN`]: a
//!   machine that was stopped so lately booted since. One that says
//!   a boot and never stood stopped in the node's own reading says
//!   it on its own word alone, and could say it for good.
//!
//! All of it is in memory, read anew at each look: a node that
//! starts again believes no boot until it has read the machine
//! stopped, and a node that isn't armed reads every machine as it
//! says itself, since it acts on nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use tokio::time::Instant;

use super::super::Shared;
use super::armed::May;
use super::empties::Hands;
use super::listed_by::{LISTED_BY_AT, Placers};
use crate::facts::{self, Readiness, RunsListed};
use crate::store::Store;

/// For how long after the node last read a machine stopped a boot
/// that machine says is believed: twenty-two minutes, the twenty a
/// look passes a machine for after its boot
/// ([`super::passes::BOOTED_HOLDS`]) and the two a boot may be said
/// ahead of this node's clock.
pub(super) const BORNE_WITHIN: Duration = Duration::from_secs(22 * 60);

/// How many placers a line of the log names at most; the rest are
/// counted.
const SAID_MOST: usize = 8;

/// What an armed node believes, from one look to the next.
#[derive(Debug, Default)]
pub(super) struct Believes {
    /// The placers' machines root's file names, each with how many
    /// its list keeps at the most: none while the node isn't armed,
    /// and every machine is then read as it says itself.
    placers: Option<Placers>,
    /// The machines root's arming file or the node's book holds.
    holds: BTreeSet<String>,
    /// When the node last read each machine stopped on its
    /// provider's word, within [`BORNE_WITHIN`].
    stood: BTreeMap<String, Instant>,
    /// What the node's log was last told of the placers, so it is
    /// told once as that changes.
    told: Option<String>,
}

impl Believes {
    /// Takes what an armed look holds: the `placers` root's file
    /// names and the machines root's arming file or the node's book
    /// `holds`. Answers what the node's log is told where the
    /// placers differ from the look before.
    pub(super) fn armed(&mut self, placers: Placers, holds: BTreeSet<String>) -> Option<String> {
        let said = said(&placers);
        self.placers = Some(placers);
        self.holds = holds;
        if self.told.as_ref() == Some(&said) {
            return None;
        }
        self.told = Some(said.clone());
        Some(said)
    }

    /// Takes that the node isn't armed at a look: it reads every
    /// machine as it says itself until it is armed again.
    pub(super) fn unarmed(&mut self) {
        self.placers = None;
        self.holds.clear();
        self.told = None;
    }

    /// `machines` as the node believes them at `now`
    /// ([`Self::of`]), having kept which of them read stopped on
    /// their provider's word, so a boot one of them says after is
    /// believed.
    pub(super) fn read(
        &mut self,
        machines: Vec<facts::Machine>,
        now: Instant,
    ) -> Vec<facts::Machine> {
        (self.stood).retain(|_, at| now.saturating_duration_since(*at) < BORNE_WITHIN);
        let stopped = |one: &&facts::Machine| {
            let by_provider = |said: &facts::Stopped| !said.runs_still();
            one.state == Readiness::Stopped && one.stopped.as_ref().is_some_and(by_provider)
        };
        for one in machines.iter().filter(stopped) {
            self.stood.insert(one.name.clone(), now);
        }
        self.of(machines, now)
    }

    /// `machines` as the node believes them at `now`: each as it
    /// says itself where the node isn't armed, and else with no
    /// boot the node's own reading doesn't bear out, no list but a
    /// placer's, that list held to the machines the node holds and
    /// to what its line lets ([`Self::keeps`]), and no count of what
    /// a list lacks but a placer's or nought.
    pub(super) fn of(
        &self,
        mut machines: Vec<facts::Machine>,
        now: Instant,
    ) -> Vec<facts::Machine> {
        let Some(placers) = &self.placers else {
            return machines;
        };
        let lately = |at: &Instant| now.saturating_duration_since(*at) < BORNE_WITHIN;
        for one in &mut machines {
            if !self.stood.get(&one.name).is_some_and(lately) {
                one.booted = None;
            }
            let Some(most) = placers.get(&one.name) else {
                one.runs_listed = None;
                if let Some(held) = one.unplaced.as_deref_mut() {
                    held.machines_short = held.machines_short.filter(|short| *short == 0);
                }
                continue;
            };
            if let Some(list) = one.runs_listed.as_deref_mut() {
                self.keeps(list, *most);
            }
        }
        machines
    }

    /// Holds `list`, a placer's, to what the node believes of it:
    /// the names the node holds, in the order said and each once,
    /// `most` of them at the most, and the one it lets go only
    /// where that is one of those.
    fn keeps(&self, list: &mut RunsListed, most: usize) {
        let mut kept: Vec<String> = Vec::new();
        for name in std::mem::take(&mut list.machines) {
            if kept.len() < most && self.holds.contains(&name) && !kept.contains(&name) {
                kept.push(name);
            }
        }
        list.lets_go.take_if(|gone| !kept.contains(gone));
        list.machines = kept;
    }
}

/// What the node's log is told of the `placers` root's file names:
/// each with how many its list keeps at the most, [`SAID_MOST`] of
/// them named and the rest counted, or that it names none.
fn said(placers: &Placers) -> String {
    if placers.is_empty() {
        return format!("believes no placer's list: no file at {LISTED_BY_AT} names a placer");
    }
    let each = |(name, most): (&String, &usize)| format!("{name} ({most} at the most)");
    let mut named: Vec<String> = placers.iter().take(SAID_MOST).map(each).collect();
    let more = placers.len().saturating_sub(SAID_MOST);
    if more > 0 {
        named.push(format!("{more} more"));
    }
    format!(
        "believes the lists of the placers root's file at {LISTED_BY_AT} names: {}",
        named.join(", ")
    )
}

impl<S: Store> Shared<S> {
    /// The machines this node holds, its own among them, as a look
    /// believes them ([`Believes::read`]): where the look is armed,
    /// by the machines root's arming file names, `may`, the makes
    /// its book holds and the `placers` root's file names, of which
    /// its log is told as they change; and each as it says itself
    /// where it isn't. A book that can't be read holds none: the
    /// machines root's file names are believed all the same. What
    /// it believes is kept with the starts `hands` holds.
    pub(super) async fn believed(
        &self,
        may: Option<&May>,
        placers: Placers,
        hands: &mut Hands,
    ) -> Vec<facts::Machine> {
        let believes = &mut hands.starting.believes;
        if let Some(may) = may {
            let book = self.book.clone();
            let booked = tokio::task::spawn_blocking(move || book.standing()).await;
            let booked = booked.ok().and_then(Result::ok);
            let booked = booked.into_iter().flat_map(|standing| standing.made);
            let holds = booked.map(|made| made.machine);
            let holds = holds.chain(may.keys().cloned()).collect();
            if let Some(said) = believes.armed(placers, holds) {
                said!("{said}");
            }
        } else {
            believes.unarmed();
        }
        believes.read(self.as_heard(self.machines()), Instant::now())
    }
}
