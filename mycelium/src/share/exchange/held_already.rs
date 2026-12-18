//! What a worker says to the machine that made it of a copy it
//! holds already as that machine sends or names it: a text the
//! worker beside it brought first. That machine keeps a worker as
//! holding a file only by the worker's own word of it, and no look
//! says a file whose state the other end has said, so each such
//! copy is answered here: one sent whole with what this end holds
//! of it, and one named again while this link still waited to ask
//! for it by the next look.
//!
//! Each word answers one of that machine's, a body or a naming of
//! a file this link waited on, and that machine answers a copy held
//! as its own with nothing, so a link says no more of these than
//! the bodies sent on it and the asks it waited to make. A link
//! that begins waits on no ask and is sent no body of a file it
//! holds, so it says none.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use super::{Exchange, Ledger, Made, Say, State};

impl Exchange {
    /// What this end says it holds of file `key` of quest `id` once
    /// a whole copy of it came as `theirs` and `ledger` holds what
    /// that left: the file, where the copy was `entered`; and, to
    /// the machine that made this one, the file held already under
    /// the hash sent ([`held_as`]), which a worker beside this one
    /// brought before the body asked of that machine came. Unsaid,
    /// a wait there for the quest to reach this machine reads the
    /// file as lacking for as long as the link stands.
    pub(super) fn says_held(
        &self,
        (id, key): (&str, &str),
        ledger: &Ledger,
        entered: bool,
        theirs: &State,
    ) -> Option<Say> {
        let state = ledger.state_of(key);
        let already = self.made == Made::ByTheOther && held_as(&state, theirs);
        (entered || already).then(|| Say::Holds {
            quest: id.to_owned(),
            files: BTreeMap::from([(key.to_owned(), state)]),
        })
    }

    /// Asks for each of `files` the other end holds of quest `id`
    /// that this end should take, as [`Self::held`] does, and keeps
    /// for the next look to say each this link waited to ask for
    /// ([`Self::waited_for`]) that this end holds by now under the
    /// hash named ([`held_as`]): hearing it named lets the wait go
    /// and asks nothing, so no body of it comes to be answered
    /// ([`Self::says_held`]). A ledger that can't be looked at
    /// keeps none, and each is said as it next changes.
    pub(super) fn held_waited(
        &mut self,
        id: &str,
        files: &BTreeMap<String, State>,
    ) -> io::Result<Vec<Say>> {
        let waited = self.waited_for(id, files);
        let wants = self.held(id, files.clone())?;
        if waited.is_empty() {
            return Ok(wants);
        }
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return Ok(wants);
        };
        let held = |key: &String| {
            let named = files.get(key);
            named.is_some_and(|theirs| held_as(&ledger.state_of(key), theirs))
        };
        for key in waited.into_iter().filter(held) {
            self.unsay(id, &key);
        }
        Ok(wants)
    }

    /// Those of `files`, which the machine that made this one names
    /// of quest `id`, that this link waits to ask it for, or asked
    /// and was never answered. An ask on its way is none of them:
    /// its body comes. No other end's naming is read so.
    fn waited_for(&self, id: &str, files: &BTreeMap<String, State>) -> Vec<String> {
        if self.made != Made::ByTheOther {
            return Vec::new();
        }
        let asked = self.unanswered.iter();
        let lapsed: BTreeSet<&String> = asked
            .filter_map(|(quest, key)| (quest == id).then_some(key))
            .collect();
        let queued = self.to_want.get(id);
        let waits = |key: &&String| {
            lapsed.contains(*key) || queued.is_some_and(|queued| queued.contains(*key))
        };
        files.keys().filter(waits).cloned().collect()
    }
}

/// Whether `ours` is a file that is there under the hash `theirs`
/// names: a deletion names none, and is held as nothing.
fn held_as(ours: &State, theirs: &State) -> bool {
    let named = theirs.hash.as_ref();
    named.is_some_and(|named| ours.hash.as_ref() == Some(named))
}
