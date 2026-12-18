//! What a wait counts of the hyphae above the one it waits for:
//! whose READMEs they are, what the machine said it holds of each,
//! and which of those it lacks a wait for a worker given a session
//! leaves out, the worker holding another copy of it.
//!
//! A hypha above is another live hypha's: its own session writes its
//! README, and that README crosses by that hypha's own share, not by
//! the gift of the hypha under it. A session reads it for what
//! orchestrates its own hypha, from the copy its machine's hyphae
//! hold, whichever that is, and from the copy its carry brought
//! where they hold none. So a worker given a session is held to this
//! end's version of each file of the hypha given, and of a README
//! above only to holding a copy of it at all. A lead that writes its
//! README as a session waits to leave it, or a README that crosses
//! no longer, then keeps no session on the machine it rests on.

use std::collections::BTreeMap;
use std::io;

use super::super::exchange::Places;
use super::super::ledger::{is_quest, part::Column};
use super::super::settle::State;
use super::Reached;

/// A quest's README, by its key.
pub(super) const README: &str = "record/README.md";

/// The quests above `quest` whose READMEs a wait for `to` may count:
/// those last kept for `to`, given the quest to write or as a session,
/// that the line read alone serves it now ([`Places::above_served`]) and
/// this machine shares still, whatever a look of its link can list, and
/// where none is kept those the READMEs here name ([`Places::above`]).
/// [`super::reach`] counts either once, as its wait begins, and asks at
/// each look.
pub(super) fn above_for(places: &Places, quest: &str, to: &str) -> Vec<String> {
    if places.above_given(to, quest).is_empty() {
        return places.above(quest);
    }
    let ledgers = places.ledgers();
    let served = places.above_served(to, quest).into_iter();
    served.filter(|above| ledgers.shares(above)).collect()
}

/// What `to` last said it holds of `quest`, if it said it shares it or,
/// a worker given it, that it holds it
/// ([`super::super::ledger::Ledger::read`]), and of the READMEs of the
/// quests above it, keyed as [`super::awaited`] keys them.
pub(super) fn held_there(
    places: &Places,
    quest: &str,
    to: &str,
    above: bool,
) -> io::Result<Option<BTreeMap<String, State>>> {
    let theirs = |id: &str| -> io::Result<Option<Column<State>>> {
        let mut ledger = places.ledgers().hold(id)?.ledger;
        Ok(ledger.theirs.remove(to).or_else(|| ledger.read.remove(to)))
    };
    let Some(mut files) = theirs(quest)?.map(BTreeMap::from) else {
        return Ok(None);
    };
    if !above {
        return Ok(Some(files));
    }
    for parent in above_for(places, quest, to) {
        if let Some(readme) = theirs(&parent)?.and_then(|mut held| held.remove(README)) {
            files.insert(format!("{parent}/{README}"), readme);
        }
    }
    Ok(Some(files))
}

/// The hypha above whose README `key` names, as [`super::awaited`]
/// keys one: none for a file of the hypha waited for itself, whose
/// key opens with where it lies and never with a hypha's id.
pub(super) fn above_of(key: &str) -> Option<&str> {
    let (above, readme) = key.split_once('/')?;
    (readme == README && is_quest(above)).then_some(above)
}

/// Whether the ledger of the hypha `above` names `to`, a worker, as
/// holding a copy of its README: the copy of this end's that the
/// worker last said it held, which the ledger keeps once the worker
/// names another ([`super::super::ledger::Ledger::built_on`]). A
/// worker that never said it held one is named as holding none. One
/// that removed its copy after is named still: nothing in the ledger
/// tells that apart, and a session arriving there reads its carry's
/// copy.
fn holds_a_copy(places: &Places, above: &str, to: &str) -> io::Result<bool> {
    // Looked at, not held: this changes nothing, and a wait looks
    // as often as its ledgers move.
    let ledger = places.ledgers().look(above)?;
    Ok(ledger.built_on(to, README).is_some())
}

/// `lacks`, the files of `quest` that `to` lacks at this end's
/// versions, without the READMEs above that `to` holds another copy
/// of ([`holds_a_copy`]), and those apart, where `to` is a worker
/// given a session on `quest`: a wait neither waits for one nor
/// counts it, and names it, so `spent`, how many files the wait
/// leaves uncounted, comes back raised by each. Any other machine is
/// held to each, as a worker given the quest to write is, and a
/// README above that the worker holds no copy of is lacked by a
/// session's worker too.
pub(super) fn behind(
    places: &Places,
    (quest, to): (&str, &str),
    (lacks, spent): (Vec<String>, usize),
) -> io::Result<(Vec<String>, usize, Vec<String>)> {
    let named = lacks.iter().any(|key| above_of(key).is_some());
    if !named || !places.given_a_session(to, quest) {
        return Ok((lacks, spent, Vec::new()));
    }
    let (mut lacked, mut behind) = (Vec::new(), Vec::new());
    for key in lacks {
        let held = match above_of(&key) {
            Some(above) => holds_a_copy(places, above, to)?,
            None => false,
        };
        if held {
            behind.push(key);
        } else {
            lacked.push(key);
        }
    }
    Ok((lacked, spent + behind.len(), behind))
}

impl Reached {
    /// What a share that found the machine holding the quest says of
    /// the READMEs above that it holds another copy of
    /// ([`Self::above_behind`]), for whoever reads the log of what
    /// asked the share: a session that leaves for the machine reads
    /// those copies there. Nothing where it names none, or where the
    /// machine doesn't hold the quest, whose answer says why.
    #[must_use]
    pub fn above_behind_said(&self) -> Option<String> {
        if !self.held || self.above_behind.is_empty() {
            return None;
        }
        let (to, quest) = (&self.machine, &self.quest);
        let keys = self.above_behind.join(", ");
        Some(format!(
            "{to} holds {quest} and, above it, another copy than this machine's of {keys}: \
             the wait counts a README above as held where a worker given a session holds \
             any copy of it, and a session there reads the worker's copy until this \
             machine's lands"
        ))
    }
}
