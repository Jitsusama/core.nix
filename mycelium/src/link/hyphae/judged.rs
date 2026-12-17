//! One look's judging of which machines reach which quests, for the
//! share to say to the machines this one made. It asks the walk an
//! end's own ask is answered by ([`super::reaches`]), reading this
//! machine's quests once for all it judges ([`Reads`]) and, here
//! alone, its marks once too ([`Once`]). What a look judges stands
//! with the share for the looks that follow, and what one judging
//! read is shared by each link of the node that judges in the
//! round after it ([`ROUND`]). So a verdict can rest on a mark read
//! up to a round, two looks, before its own judging began, and
//! then stands the ten looks any does; one a quest first said
//! brings rests on nothing read before it was asked. On
//! 8 December 2026 a node with 73 links read every machine's marks
//! and nearly every given quest's ledger and README for each link
//! apart, 73 times in ten seconds. On
//! 7 December 2026 a node holding 75 machines' marks asked the disk
//! afresh, for each pair a look judged, whether the machine was
//! given the quest, and whether each quest up the chain was stopped
//! or begun. The reader that keeps a mark is this file's own, so an
//! end's own ask can't be handed it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::marks::Marks;
use super::reaches_reading;
use super::reads::Reads;
use crate::share::exchange::{BegunListed, Places};
use crate::share::ledger::Ledgers;

/// How long at most what one judging read is shared by the other
/// links of its node that judge after it: two looks, where a link
/// judges every tenth of its own. Each look more that a round
/// lasted would age by a look every verdict made late in it, and
/// with 73 links two looks already hold a fifth of them (KP0L6A
/// 919f10c1, 8 December 2026).
pub(in crate::link) const ROUND: Duration = crate::link::LOOK_EVERY.saturating_mul(2);

/// What the links of one node read in one round of judging.
struct Round {
    /// When the judging that began it was asked.
    began: Instant,
    /// The links that judged in it, each by the machine it is with.
    links: BTreeSet<String>,
    /// What it read of the node's quests.
    reads: Reads,
    /// What it read of the node's marks.
    marks: Once,
}

/// The round the links of each node in this process judge in, by
/// where the node keeps its state and its quests: one node's in a
/// process that runs one, and each test's own. A round past its
/// time goes as the next judging takes its turn, whichever
/// node's, unless that judging was asked before the round began
/// ([`judged_since`]); the last of a node whose links judge no
/// more lies here, read by nothing, until then. A round ends
/// sooner as a link that judged in it judges again: no link
/// judges twice by what one round read.
static ROUNDS: Mutex<BTreeMap<(PathBuf, PathBuf), Round>> = Mutex::new(BTreeMap::new());

/// Has the round the links of `places`' node judge in be past its
/// end, as [`ROUND`] of waiting would.
#[cfg(test)]
pub(in crate::link) fn spend_round(places: &Places) {
    let mut rounds = ROUNDS.lock().unwrap_or_else(PoisonError::into_inner);
    let node = (places.state.clone(), places.quests.clone());
    let aged = rounds
        .get(&node)
        .and_then(|round| round.began.checked_sub(ROUND));
    match (rounds.get_mut(&node), aged) {
        (Some(round), Some(aged)) => round.began = aged,
        _ => drop(rounds.remove(&node)),
    }
}

/// Why a worker's mark couldn't be looked at: the error's kind and
/// its words, as an error is no copy of itself.
type Unlooked = (io::ErrorKind, String);

/// This machine's marks as a round's judging asks for them: each
/// asked of the disk once and kept for as long as this is, which is
/// the round its node's links judge in ([`ROUND`]). A machine's
/// marks are listed once, and a quest they don't name is asked of
/// the disk no more; one they name is still asked whether it
/// stands, once. The marks of the quests workers began are listed
/// once too, as the first quest asked of wants them
/// ([`BegunListed`]): a quest no worker's marks name then is asked
/// of the disk no more, and a mark written after is none to this
/// round, but one of a machine whose own marks the round lists
/// after: that machine's are then listed again
/// ([`Self::begun_after_gifts`]). On 16 December 2026 a node with
/// 35 links, at rest, listed them 6,679 times a minute, once a
/// quest a round.
#[derive(Default)]
struct Once {
    /// The quests each machine's marks name, or none where the marks
    /// can't be listed, which are then asked one by one.
    named: RefCell<HashMap<String, Option<BTreeSet<String>>>>,
    /// Whether each machine was given each quest asked of it that its
    /// marks name, or that no listing could say of.
    given: RefCell<HashMap<(String, String), bool>>,
    /// Whether a person stopped sharing each quest here.
    unshared: RefCell<HashMap<String, bool>>,
    /// Every worker's marks of the quests it began, once one is
    /// asked of.
    listed: RefCell<Option<BegunListed>>,
    /// Whether a worker began each quest, or why its mark couldn't be
    /// looked at.
    begun: RefCell<HashMap<String, Result<bool, Unlooked>>>,
}

impl Once {
    /// Has what this round holds of the quests workers began be no
    /// older than `machine`'s own marks, just listed: a worker's
    /// mark of a quest it begins is written before its gift of the
    /// quest, and a gift without the mark anchors what names the
    /// quest, so a gift listed after the marks were may be one whose
    /// mark they lack. Where the round listed them already,
    /// `machine`'s are listed again and what was answered by them is
    /// forgotten. Gifts that couldn't be listed are asked for one by
    /// one, later, and such a one is weighed by the marks as the
    /// round holds them.
    fn begun_after_gifts(&self, machine: &str) {
        if let Some(listed) = self.listed.borrow_mut().as_mut() {
            listed.again(machine);
            self.begun.borrow_mut().clear();
        }
    }
}

impl Marks for Once {
    fn given(&self, places: &Places, machine: &str, id: &str) -> bool {
        if !self.named.borrow().contains_key(machine) {
            #[cfg(test)]
            super::counted::mark(format!("marks of {machine}"));
            let names = places.given_named(machine).ok();
            self.named.borrow_mut().insert(machine.to_owned(), names);
            self.begun_after_gifts(machine);
        }
        let unnamed = |names: &Option<BTreeSet<String>>| {
            names.as_ref().is_some_and(|names| !names.contains(id))
        };
        if self.named.borrow().get(machine).is_some_and(unnamed) {
            return false;
        }
        let pair = (machine.to_owned(), id.to_owned());
        if let Some(given) = self.given.borrow().get(&pair) {
            return *given;
        }
        #[cfg(test)]
        super::counted::mark(format!("given {machine} {id}"));
        let given = places.given(machine, id);
        self.given.borrow_mut().insert(pair, given);
        given
    }

    fn unshared(&self, ledgers: &Ledgers, id: &str) -> bool {
        if let Some(stopped) = self.unshared.borrow().get(id) {
            return *stopped;
        }
        #[cfg(test)]
        super::counted::mark(format!("unshared {id}"));
        let stopped = ledgers.unshared(id);
        self.unshared.borrow_mut().insert(id.to_owned(), stopped);
        stopped
    }

    fn begun(&self, places: &Places, id: &str) -> io::Result<bool> {
        let again = |(kind, why): Unlooked| io::Error::new(kind, why);
        if let Some(begun) = self.begun.borrow().get(id) {
            return begun.clone().map_err(again);
        }
        let begun = {
            let mut listed = self.listed.borrow_mut();
            let listed = listed.get_or_insert_with(|| {
                #[cfg(test)]
                super::counted::mark("begun listed".to_owned());
                places.begun_listed()
            });
            listed.began(id)
        };
        let begun = begun.map_err(|error| (error.kind(), error.to_string()));
        self.begun.borrow_mut().insert(id.to_owned(), begun.clone());
        begun.map_err(again)
    }
}

/// Whether each of `asked`, a machine and a quest, reaches by this
/// machine's marks ([`super::reaches`]), in the order asked, for the
/// share to say to the machines this one made
/// ([`crate::share::exchange::Exchange::judged_by`]). What can't be
/// read reaches nothing, and nothing is logged of it here: the ask
/// that meets the same fault says so. One look's are asked as one,
/// and read this machine's quests through one [`Reads`] and its
/// marks through one [`Once`]: those of the round its node's links
/// judge in ([`judged_since`]), where this is asked as the judging
/// is. One that asks of nothing judges nothing and takes no turn.
pub(in crate::link) fn reaches_by_marks(
    places: &Places,
    asked: &[&(String, String)],
    by: &str,
    afresh: bool,
) -> Vec<bool> {
    if asked.is_empty() {
        return Vec::new();
    }
    judged_since(places, asked, by, afresh, Instant::now())
}

/// As [`reaches_by_marks`], for a judging asked at `wanted`. The
/// links of one node judge one at a time, each waiting here for
/// the one before: what the first reads, the rest find read. The
/// link with the machine `by` judges in the round that stands
/// where it hasn't judged in it and either the round began less
/// than [`ROUND`] ago and this isn't asked `afresh`, or it began
/// no earlier than `wanted`: all such a round read, it read after
/// this judging was asked, so none of it is older than what this
/// would read itself, afresh or not and however long it waited.
/// Else it begins a round. So of the judgings waiting as one
/// ends, the next reads and the rest judge by that, where each
/// would else read everything again behind the one before; and a
/// round is let go [`ROUND`] after it began, but for those that
/// were waiting since before it did.
pub(super) fn judged_since(
    places: &Places,
    asked: &[&(String, String)],
    by: &str,
    afresh: bool,
    wanted: Instant,
) -> Vec<bool> {
    let mut rounds = ROUNDS.lock().unwrap_or_else(PoisonError::into_inner);
    let now = Instant::now();
    let node = (places.state.clone(), places.quests.clone());
    let shares = rounds.get(&node).is_some_and(|round| {
        let young = !afresh && now.duration_since(round.began) < ROUND;
        !round.links.contains(by) && (young || round.began >= wanted)
    });
    rounds.retain(|of, round| (shares && *of == node) || now.duration_since(round.began) < ROUND);
    if !shares {
        rounds.remove(&node);
    }
    let round = rounds.entry(node).or_insert_with(|| Round {
        began: now,
        links: BTreeSet::new(),
        reads: Reads::default(),
        marks: Once::default(),
    });
    round.links.insert(by.to_owned());
    let reaches = |(machine, quest): &&(String, String)| {
        reaches_reading(places, machine, quest, &round.reads, &round.marks).is_ok()
    };
    asked.iter().map(reaches).collect()
}
