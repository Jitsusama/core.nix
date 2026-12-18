//! Why an armed node starts no machine that reads stopped at a
//! look: for each such machine root's file names, the one thing
//! that holds its start then ([`Start`]), said in the look's kept
//! line beside why the machine isn't stopped ([`super::whys`]). A
//! run that waits while a machine stands stopped is else explained
//! only by reading a node's log against a day of its lines.
//!
//! It is read from what the node already holds and asks no machine
//! and no provider: its askings and its count of need as the look
//! begins ([`Held`]), the file of the machines it stopped and the
//! records it keeps of the others ([`order`]). It says why no start
//! is asked, never how one went: a machine that is due is the one
//! a start would ask next, by a look whose watch holds one more or
//! by the readings between two looks, and that asking's own lines
//! say the rest.

use std::path::Path;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::armed::May;
use super::empties::Hands;
use super::listing::{Lists, Spare};
use super::starts::{self, to_start};
use super::whys::Entry;
use super::{Line, acts, needs};
use crate::balance::{Act, Reading, Verdict};
use crate::facts;
use crate::store::Store;

/// The one thing that holds the start of a machine that reads
/// stopped at a look: the first of these that is so, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Start {
    /// An asking of it by this node is under way: a look's, or a
    /// start at need.
    Asking,
    /// A start of it at need ended well and it isn't weighed yet.
    Started,
    /// An asking of it by this node ended inside
    /// [`acts::ASKED_AGAIN_AFTER`], however it ended.
    JustAsked,
    /// Nothing proves it stopped for good: the node didn't stop it
    /// by a look, and its provider's word of the stop is younger
    /// than [`acts::ASKED_AGAIN_AFTER`] or says it runs still; or,
    /// of one that left the node's records, a start asks it not
    /// yet or not at all ([`super::left_unstarted`]).
    StopUnproved,
    /// The look's watch would start none, and the readings between
    /// two looks haven't said one more together.
    NoNeed,
    /// One more is wanted, and the starts that are out cover it, or
    /// a look's start ended well inside [`starts::SETTLES_WITHIN`],
    /// which is one start out where more is wanted at once by what
    /// the placers' lists lack.
    Settling,
    /// More is wanted at once by what the placers' lists lack, and
    /// the machines the node started for them that no list names
    /// yet are as many as may stand so ([`super::needs::Asks::unlisted`]).
    Unlisted,
    /// More is wanted at once by what the placers' lists lack, and
    /// as many machines stand started for them as root's file lets
    /// ([`super::needs::Asks::standing`]).
    ListsMost,
    /// More is wanted, and another machine is asked first.
    Another,
    /// It is the one a start would ask next.
    Due,
}

/// What an armed node holds of its askings and of need as a look
/// begins, before the look's watch takes its reading.
#[derive(Debug, Default)]
pub(super) struct Held {
    /// The machine the look's one asking is of, where one is under
    /// way.
    pub(super) look: Option<String>,
    /// The machines whose start at need is under way.
    pub(super) need: Vec<String>,
    /// Those whose start at need ended well that aren't settled.
    pub(super) started: Vec<String>,
    /// Those an asking of ended lately, however it ended.
    pub(super) just_asked: Vec<String>,
    /// Whether a look's start ended well too lately for another.
    pub(super) settling: bool,
    /// Whether the readings between two looks said one more
    /// together.
    pub(super) together: bool,
    /// How many machines the look's own reading says are short,
    /// none where it doesn't say one more.
    pub(super) more: usize,
    /// How many more may be started for the lists, by the brake and
    /// by root's file, where the reading asks at once for what the
    /// placers' lists lack ([`Lists::spare`]): none where it
    /// doesn't.
    pub(super) spare: Option<Spare>,
}

impl Held {
    /// What the node holds at `now`: of its askings (`hands`), and
    /// of need as `reading` says it of the machines `others` say.
    pub(super) fn of(
        reading: &Reading,
        hands: &Hands,
        others: &[facts::Machine],
        now: Instant,
    ) -> Self {
        let pack = reading.pack.as_deref();
        let (look, ended) = hands.stopping.held(now);
        let out = hands.starting.asks.held(now);
        let unsettled = |one: &String| !needs::settled(one, pack, others);
        let short = pack.filter(|pack| pack.verdict == Some(Verdict::OneMore));
        let settling = !hands.starting.started.settled(now);
        let most = hands.starting.lists.unwrap_or(0);
        let spare = |lists: Lists| lists.spare(&hands.starting.asks, now, settling, most);
        Self {
            look,
            need: out.asking,
            started: out.started.into_iter().filter(unsettled).collect(),
            just_asked: ended.into_iter().chain(out.refused).collect(),
            settling,
            together: hands.starting.need.together(),
            more: short.map_or(0, |pack| pack.more.unwrap_or(1).max(1)),
            spare: Lists::of(pack, others).map(spare),
        }
    }

    /// How many machines the node wants started as the look that
    /// made `line` ends: none unless its watch would start one or
    /// the readings between two looks said one more together, then
    /// as many as its reading says are short, one at the least.
    fn wanted(&self, line: &Line) -> usize {
        let would = |would: &crate::balance::Would| would.act == Act::Start;
        if self.together || line.would.as_ref().is_some_and(would) {
            self.more.max(1)
        } else {
            0
        }
    }

    /// What holds the start of `machine` at the look that made
    /// `line`, with the machine asked first where another is:
    /// `order` being the machines a start may ask, the first to ask
    /// first ([`order`]).
    pub(super) fn holds(
        &self,
        machine: &str,
        line: &Line,
        order: &[String],
    ) -> (Start, Option<String>) {
        let among = |list: &[String], one: &str| list.iter().any(|other| other == one);
        let asked = |one: &str| self.look.as_deref() == Some(one) || among(&self.need, one);
        if asked(machine) {
            return (Start::Asking, None);
        }
        if among(&self.started, machine) {
            return (Start::Started, None);
        }
        if among(&self.just_asked, machine) {
            return (Start::JustAsked, None);
        }
        if !among(order, machine) {
            return (Start::StopUnproved, None);
        }
        let wanted = self.wanted(line);
        if wanted == 0 {
            return (Start::NoNeed, None);
        }
        let by_a_look = usize::from(self.settling && self.spare.is_some());
        let out = self.need.len().saturating_add(self.started.len());
        let free = wanted.saturating_sub(out.saturating_add(by_a_look));
        if (self.settling && self.spare.is_none()) || free == 0 {
            return (Start::Settling, None);
        }
        if self.spare.is_some_and(|spare| spare.unlisted == 0) {
            return (Start::Unlisted, None);
        }
        if self.spare.is_some_and(|spare| spare.most == 0) {
            return (Start::ListsMost, None);
        }
        let free = self.spare.map_or(free, |spare| free.min(spare.least()));
        let free_to_ask = |one: &&String| {
            !asked(one) && !among(&self.started, one) && !among(&self.just_asked, one)
        };
        let mut next = order.iter().filter(free_to_ask);
        let first = next.next();
        let ahead = |one: &String| one == machine;
        if first.is_some_and(ahead) || next.take(free.saturating_sub(1)).any(ahead) {
            return (Start::Due, None);
        }
        (Start::Another, first.cloned())
    }
}

/// The machines a start may ask at `now`, the first to ask first:
/// those the node `may` act on that it `kept` as stopped or whose
/// record among `others` proves them stopped ([`to_start`]), the
/// last stopped first, none of them its `own` or one it kept that
/// says itself now.
pub(super) fn order(
    own: &str,
    may: &May,
    others: &[facts::Machine],
    kept: &[String],
    now: Timestamp,
) -> Vec<String> {
    let says =
        |name: &String| (others.iter()).any(|one| one.name == *name && acts::said_now(one, now));
    let up = |name: &String| kept.contains(name) && says(name);
    (to_start(may, others, kept, now).into_iter().rev())
        .filter(|one| one != own && may.contains_key(one) && !up(one))
        .collect()
}

impl<S: Store> Shared<S> {
    /// Says of each of `machines` that reads stopped, at the look
    /// that made `line`, what holds its start ([`Held::holds`]), by
    /// what the node `held` as the look began, the file in `folder`
    /// of the machines it stopped and the records it keeps of the
    /// others. Nothing is said where no machine reads stopped, the
    /// file then unread, or where the file can't be read, which the
    /// node's log is told as a start is next judged.
    pub(super) async fn unstarted(
        &self,
        line: &Line,
        may: &May,
        held: &Held,
        folder: &Path,
        machines: &mut [Entry],
    ) {
        if !machines.iter().any(Entry::stopped) {
            return;
        }
        let within = folder.to_owned();
        let read = tokio::task::spawn_blocking(move || starts::stopped(&within));
        let Ok(Ok(kept)) = read.await else {
            return;
        };
        let order = order(&self.machine, may, &self.others(), &kept, Timestamp::now());
        for entry in machines.iter_mut().filter(|entry| entry.stopped()) {
            let (start, of) = held.holds(entry.machine(), line, &order);
            entry.unstarted(start, of);
        }
    }
}
