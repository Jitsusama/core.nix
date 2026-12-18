//! What is asked of a worker given a hypha only to read: its own
//! journal of a day, the one file of the record taken from it, in
//! the turns and within the bounds a worker given the hypha to
//! write is asked a file in.

use std::collections::BTreeMap;

use super::{Exchange, Say, State, journey};

impl Exchange {
    /// Whether file `key` of quest `id`, sent by the other end, is
    /// its own journal of a day ([`Self::takes_own`]) that this link
    /// asked it for and hasn't taken yet. One it sends unasked, or
    /// while the ask waits its turn, is said as any file a reader
    /// sends is, once a link ([`Self::takes`]), and not at each
    /// sending.
    pub(super) fn asked_own(&self, id: &str, key: &str) -> bool {
        let file = (id.to_owned(), key.to_owned());
        let asked = self.wanted.contains_key(&file) || self.unanswered.contains(&file);
        asked && self.takes_own(id, key)
    }

    /// Asks the other end, a worker given quest `id` only to read,
    /// for its own journal of each day that `files` names
    /// ([`journey::own_day`]), as a worker given the quest to write is
    /// asked for a file, within the same bounds and in the same
    /// turns ([`Self::written_by_worker`]), and for no other file.
    pub(super) fn asks_own(&mut self, id: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        let own = |(key, _): &(&String, &State)| journey::own_day(key, &self.other);
        let own: BTreeMap<String, State> = (files.iter().filter(own))
            .map(|(key, theirs)| (key.clone(), theirs.clone()))
            .collect();
        // Never of a quest it is served for the README above its own.
        if own.is_empty() || self.above_alone(id) {
            return Vec::new();
        }
        self.written_by_worker(id, &own)
    }

    /// Forgets all this link asked of quest `id`, and would ask in its
    /// turn, of the other end, a worker given the quest only to read,
    /// but its own journal of each day ([`Self::takes_own`]): the one
    /// file asked of such a worker, so what was asked of it while it
    /// was given the quest to write is asked no longer.
    pub(super) fn asks_own_alone(&mut self, id: &str) {
        let reads = self.lent() && !self.undeclared && self.serves(id);
        let reads = reads && !self.above_alone(id);
        let other = self.other.clone();
        let own = |key: &str| reads && journey::own_day(key, &other);
        if let Some(queued) = self.to_want.get_mut(id) {
            queued.retain(|key| own(key));
            if queued.is_empty() {
                self.to_want.remove(id);
            }
        }
        self.wanted
            .retain(|(quest, key), _| quest != id || own(key));
        self.unanswered
            .retain(|(quest, key)| quest != id || own(key));
    }
}
