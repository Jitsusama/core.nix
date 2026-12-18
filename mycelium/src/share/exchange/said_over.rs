//! The version this end says its copy of a file over, to a worker
//! that holds a count this end's ledger never takes: kept as the
//! worker says it holds this end's copy, and kept on as it says it
//! holds one this end sent it before, under no change of its own
//! past that version, which is its word of a copy come as this end
//! wrote the file again. A link keeps it no longer than it stands,
//! so of a worker given the quest only to read it is kept anew as
//! the worker names any earlier copy of this end's own, and this
//! end's copy is said to it again over that.

use std::collections::BTreeMap;

use super::{Exchange, Ledger, Say, Standing, State, Version};

/// What a link keeps of the other end's word, a worker's, of its
/// files, to say this end's own copies over.
#[derive(Default)]
pub(super) struct Over {
    /// The version the worker last said of each file whose copy this
    /// end then held alike or settled against its own, by quest and
    /// file: whatever this end says of the file to that worker is
    /// said over it ([`Exchange::over_theirs`]), the counts of other
    /// machines among them, which no ledger takes of a worker, so one
    /// holding a count this end's lacks reads this end's copy newer
    /// and takes it. Forgotten as the worker says the file again,
    /// until that copy is settled too, so nothing it wrote and hasn't
    /// sent is said over; but kept on where it says a copy this end
    /// sent it before ([`Exchange::held_alike`]).
    pub(super) versions: BTreeMap<String, BTreeMap<String, Version>>,
}

impl Over {
    /// Forgets all that is kept of quest `id`, as it is renamed.
    pub(super) fn forget(&mut self, id: &str) {
        self.versions.remove(id);
    }
}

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
    ///
    /// A worker given the quest only to read has nothing asked of it,
    /// so one that holds an earlier copy of this end's
    /// ([`holds_one_earlier`]) under a version this end said nothing
    /// over, as it does once its link has begun again, would stay on
    /// that copy for good: its version is kept too, and what is
    /// answered says this end's copy again, over it, for the worker to
    /// take. Bytes this end never sent it are its own writing, kept
    /// as no version and said over by nothing.
    pub(super) fn held_alike(&mut self, id: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return Vec::new();
        };
        let reads = !self.undeclared && !self.writes(id);
        let mut again = BTreeMap::new();
        for (key, theirs) in files {
            let kept = self.settled.versions.get_mut(id);
            let said = kept.and_then(|kept| kept.remove(key));
            let alike = theirs.hash.is_some()
                && ledger.files.get(key).is_some_and(|ours| {
                    ours.hash == theirs.hash && !ours.version.holds(&theirs.version)
                });
            let sent = |said| holds_one_sent(&ledger, &self.other, key, theirs, &said);
            let sent = said.is_some_and(sent);
            let earlier = reads && !sent && holds_one_earlier(&ledger, &self.other, key, theirs);
            if alike || sent || earlier {
                self.settle_over(id, key, &theirs.version);
            }
            if earlier {
                again.insert(key.clone(), ledger.state_of(key));
            }
        }
        if again.is_empty() {
            return Vec::new();
        }
        let quest = id.to_owned();
        vec![Say::Holds {
            quest,
            files: again,
        }]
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
        let said = self.settled.versions.get(id);
        let said = said.and_then(|kept| kept.get(key));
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

/// Whether the worker `other` holds, as `theirs`, bytes of file `key`
/// that are an earlier copy of this end's own, by this end's ledger
/// alone: the copy it last said it held ([`Ledger::built_on`]) or one
/// this end sent it since ([`Ledger::sent_since`]), where this end
/// holds another now under a version written apart from the worker's,
/// which the worker reads so too and takes neither. One this end's
/// version holds it reads as behind already, and one under a version
/// that holds this end's is the worker's return to those bytes over
/// this end's newer copy, its own change as any is. Written apart,
/// it holds nothing this end never held, whatever it wrote between.
fn holds_one_earlier(ledger: &Ledger, other: &str, key: &str, theirs: &State) -> bool {
    let ours = ledger.state_of(key);
    let Some(hash) = theirs.hash.as_deref() else {
        return false;
    };
    let sent = || ledger.sent_since(other, key, hash);
    ours.hash.as_deref().is_some_and(|ours| ours != hash)
        && ours.version.against(&theirs.version) == Standing::Apart
        && (ledger.built_on(other, key) == Some(hash) || sent())
}
