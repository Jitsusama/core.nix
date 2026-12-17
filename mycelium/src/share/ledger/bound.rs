//! What a ledger holds of other machines and of workers, bound to
//! the files this machine holds.

use super::super::settle::State;
use super::Ledger;
use super::stretches::Stretches;

impl Ledger {
    /// Keeps what the other machines hold, and what the workers given the
    /// quest read and were sent, to the files this one holds, answering
    /// whether any dropped out. Of a file this one holds deleted, another
    /// machine's deletion is kept, so it is known when every machine
    /// holds it deleted; so is the count it was weighed at
    /// ([`Self::weighed`]), which goes only with the file's whole entry.
    pub fn bound_theirs(&mut self) -> bool {
        let files = &self.files;
        let live = |key: &String| files.get(key).is_some_and(|entry| entry.hash.is_some());
        let mut dropped = self.theirs.keep_only_in_each(|key, state| {
            let held = files.get(key);
            held.is_some_and(|entry| entry.hash.is_some() == state.hash.is_some())
        });
        let read = |key: &String, state: &State| state.hash.is_some() && live(key);
        dropped |= self.read.keep_only_in_each(read);
        dropped |= self.sent.keep_only_in_each(|key, _| live(key));
        if self.sent.values().any(Stretches::is_empty) {
            self.sent.retain(|_, sent| !sent.is_empty());
        }
        dropped |= self.weighed.keep_only(|key, _| files.contains_key(key));
        dropped |= self.by_workers.keep_only(|key, _| live(key));
        dropped
    }
}
