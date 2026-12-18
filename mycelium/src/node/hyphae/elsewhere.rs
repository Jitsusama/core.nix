//! The quests a node read from another machine: which machine each
//! was read from, and its record as that machine answered it.
//!
//! An agents' machine's node holds the quests its machine was given. One it
//! asked the machine it hangs from for, or a machine beside it, it knows
//! only by having read it, so this is all its list can say of a quest
//! it doesn't hold, and from which machine. It is kept in memory
//! alone, so it is gone as the node stops, and it is bounded: the
//! last [`MOST`] quests read, the one read longest ago going first,
//! and no record longer than [`LONGEST`], which is not remembered at
//! all. The machine is the name this node's link knows it by, never a
//! word the record carries.
//!
//! Beside them it remembers the quests no machine beside it held
//! ([`Unheld`]): one whose round of those machines ended with none
//! answering it and none saying to ask again is asked of none of
//! them for [`UNHELD_FOR`], so a reader that asks over and over
//! for an id nobody holds costs them one round in that time and
//! not one each ask. It is kept in memory alone too, and bounded
//! as the quests read are.
//!
//! A quest may be asked for by its tag, the letters its id ends in
//! ([`tagged`]). One read so is remembered under the id its record
//! says, so the list names it once however it was asked for; and a
//! round that found none is remembered under the tag, which a tag
//! and each id that ends in it come to, so the two buy one round
//! in that time between them and not one each.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::time::Instant;

use crate::link::hyphae::tagged;

/// The most quests remembered as read from another machine.
pub(in crate::node) const MOST: usize = 64;

/// The longest record remembered, in bytes as it is written. An
/// index's own record of a quest is a few hundred bytes, and about
/// 14 KiB where it names the most documents an index lists, 128 by
/// 64 letters each; one past this was written by a machine that
/// means this one no good, and the list says nothing of it.
pub(in crate::node) const LONGEST: usize = 16 * 1024;

/// One quest's record as another machine answered it.
struct Read {
    /// The machine that answered, as this node's link names it.
    from: String,
    /// Its record of the quest.
    record: Value,
    /// How many reads were remembered before this one, so the one
    /// read longest ago is known.
    turn: u64,
}

/// The quests read from another machine, by id.
#[derive(Default)]
pub(in crate::node) struct Elsewhere(Mutex<(u64, BTreeMap<String, Read>)>);

impl Elsewhere {
    /// Remembers that `from` answered `record` for the quest `quest`,
    /// in place of what was remembered of that quest. A record past
    /// [`LONGEST`] is not remembered, and what was remembered of its
    /// quest is forgotten, since it is no longer what was last read.
    /// A quest asked for by its tag is remembered under the id the
    /// record says, where that id ends in the tag.
    pub(in crate::node) fn read(&self, quest: &str, from: &str, record: &Value) {
        let quest = tagged::id_answered(quest, record).unwrap_or(quest);
        let mut kept = self.kept();
        if record.to_string().len() > LONGEST {
            kept.1.remove(quest);
            return;
        }
        kept.0 += 1;
        let read = Read {
            from: from.to_owned(),
            record: record.clone(),
            turn: kept.0,
        };
        kept.1.insert(quest.to_owned(), read);
        while kept.1.len() > MOST {
            let oldest = kept.1.iter().min_by_key(|(_, read)| read.turn);
            let Some(oldest) = oldest.map(|(quest, _)| quest.clone()) else {
                break;
            };
            kept.1.remove(&oldest);
        }
    }

    /// Each quest remembered that `held` doesn't say this node's own
    /// index holds now, in the order of their ids: `{"from",
    /// "record"}`. One the index holds is forgotten, since the list
    /// says it as this node's own from then on.
    pub(in crate::node) fn listed(&self, held: impl Fn(&str) -> bool) -> Vec<Value> {
        let mut kept = self.kept();
        kept.1.retain(|quest, _| !held(quest));
        kept.1
            .values()
            .map(|read| json!({"from": read.from, "record": read.record}))
            .collect()
    }

    /// What is remembered, whatever a thread that held it came to.
    fn kept(&self) -> MutexGuard<'_, (u64, BTreeMap<String, Read>)> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// How long a quest no machine beside this one held is asked of
/// none of them again.
pub(in crate::node) const UNHELD_FOR: Duration = Duration::from_secs(60);

/// The quests no machine beside this one held, by the tag each id
/// ends in ([`tagged::tag_of`]), and when the round that found each
/// so ended.
#[derive(Default)]
pub(in crate::node) struct Unheld(Mutex<BTreeMap<String, Instant>>);

impl Unheld {
    /// Remembers that a round of the machines beside this one, ended
    /// now, found none to hold `quest`. What was remembered longer
    /// ago than [`UNHELD_FOR`] is forgotten, and past [`MOST`] the
    /// one remembered longest goes first.
    pub(in crate::node) fn found_none(&self, quest: &str) {
        let quest = tagged::tag_of(quest);
        let now = Instant::now();
        let mut kept = self.kept();
        kept.retain(|_, ended| now.duration_since(*ended) < UNHELD_FOR);
        kept.insert(quest.to_owned(), now);
        while kept.len() > MOST {
            let oldest = kept.iter().min_by_key(|(_, ended)| **ended);
            let Some(oldest) = oldest.map(|(quest, _)| quest.clone()) else {
                break;
            };
            kept.remove(&oldest);
        }
    }

    /// Whether a round that found none to hold `quest` ended within
    /// the last [`UNHELD_FOR`].
    pub(in crate::node) fn lately(&self, quest: &str) -> bool {
        let ended = self.kept().get(tagged::tag_of(quest)).copied();
        ended.is_some_and(|ended| ended.elapsed() < UNHELD_FOR)
    }

    /// What is remembered, whatever a thread that held it came to.
    fn kept(&self) -> MutexGuard<'_, BTreeMap<String, Instant>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
