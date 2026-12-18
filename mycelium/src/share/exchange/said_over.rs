//! The version this end says its copy of a file over, to a worker
//! that holds a count this end's ledger never takes: kept as the
//! worker says it holds this end's copy, and kept on as it says it
//! holds one this end sent it before, under no change of its own
//! past that version, which is its word of a copy come as this end
//! wrote the file again.

use std::collections::BTreeMap;

use super::{Exchange, Ledger, State, Version};

impl Exchange {
    /// Forgets the version kept of each of `files` of quest `id` as the
    /// other end, a worker, says it again, since what it holds now may
    /// be a copy this end has yet to read, and keeps the version of one
    /// it holds as this end does, where this end's ledger holds less
    /// ([`Self::settle_over`]): what this end writes of it next is then
    /// said over that, and the worker takes it. One it holds as this
    /// end sent it before ([`holds_one_sent`]) is this end's own copy too,
    /// so its version is kept as well: forgotten, what this end wrote
    /// since would be said over no count of the worker's, and the
    /// worker would read the two as written apart and take neither.
    pub(super) fn held_alike(&mut self, id: &str, files: &BTreeMap<String, State>) {
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return;
        };
        for (key, theirs) in files {
            let kept = self.settled.get_mut(id);
            let said = kept.and_then(|kept| kept.remove(key));
            let alike = theirs.hash.is_some()
                && ledger.files.get(key).is_some_and(|ours| {
                    ours.hash == theirs.hash && !ours.version.holds(&theirs.version)
                });
            let sent = |said| holds_one_sent(&ledger, &self.other, key, theirs, &said);
            let sent = said.is_some_and(sent);
            if alike || sent {
                self.settle_over(id, key, &theirs.version);
            }
        }
    }

    /// Whether this end has seen every change the other end, a worker,
    /// says it made itself of file `key` of quest `id`, which it says
    /// it holds at `theirs`: this end's version of the file, `ours`,
    /// holds them, or the version this end says its copy over does
    /// ([`Self::held_alike`]), which is kept only of a copy of this
    /// end's own.
    pub(super) fn seen_of_theirs(
        &self,
        (id, key): (&str, &str),
        ours: &Version,
        theirs: &Version,
    ) -> bool {
        let own = theirs.of(&self.other);
        let said = self.settled.get(id).and_then(|kept| kept.get(key));
        ours.holds(&own) || said.is_some_and(|said| said.holds(&own))
    }
}

/// Whether the worker `other` holds, as `theirs`, a copy of file `key`
/// that this end sent it before the one it holds now
/// ([`Ledger::sent_since`]), under no change of its own past `said`,
/// the version this end said that copy over: its word of the copy
/// came as this end wrote the file again, and it wrote nothing. One
/// under a change of its own past `said` is its own return to those
/// bytes, and its writing as any is.
fn holds_one_sent(ledger: &Ledger, other: &str, key: &str, theirs: &State, said: &Version) -> bool {
    let ours = ledger.state_of(key);
    let sent = |hash: &String| ledger.sent_since(other, key, hash);
    ours.hash.is_some()
        && ours.hash != theirs.hash
        && theirs.hash.as_ref().is_some_and(sent)
        && said.holds(&theirs.version.of(other))
}
