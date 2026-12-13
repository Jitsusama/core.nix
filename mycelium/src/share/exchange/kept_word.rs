//! What a worker says it holds of a quest, kept on its link to hear at
//! a later look: of one not yet given it, of one whose record here
//! waits for a lasting machine's copy, and of one whose ledger here
//! is there and can't be read.

use std::collections::BTreeMap;
use std::io;

use super::ended_here::{Waits, unread};
use super::{Exchange, MOST_FILES, Say, State};

impl Exchange {
    /// Keeps what a worker says it holds of quest `id`, which this machine
    /// shares but hasn't given it ([`Self::keeps_ungiven`]), to hear once
    /// it is given ([`Exchange::ungiven_holds`]), up to [`MOST_FILES`]
    /// files a quest, as many as a shared quest holds.
    pub(super) fn keep_ungiven(&mut self, id: String, files: BTreeMap<String, State>) {
        if !self.ungiven_holds.contains_key(&id) {
            said!(
                "{} holds {id}, not given it yet, so what it holds counts once it is",
                self.other
            );
        }
        self.keep_to_hear(id, files);
    }

    /// Keeps `files`, what a worker says it holds of quest `id`, to
    /// hear at a later look ([`Exchange::ungiven_holds`]), up to
    /// [`MOST_FILES`] files a quest.
    fn keep_to_hear(&mut self, id: String, files: BTreeMap<String, State>) {
        let kept = self.ungiven_holds.entry(id).or_default();
        for (file, state) in files {
            let full = u64::try_from(kept.len()).map_or(true, |len| len >= MOST_FILES);
            if full && !kept.contains_key(&file) {
                continue;
            }
            kept.insert(file, state);
        }
    }

    /// Keeps what a worker says it holds of quest `id`, given it to
    /// write, while this machine's record of the quest waits for the
    /// copy of `from`, a lasting machine: to move aside for it, and
    /// then for that copy's README ([`Self::waits_readme`]). None of
    /// it is asked or taken until that README is here, since a record
    /// moved aside for a worker's file, or one moved whose README is
    /// yet to come, would leave the worker's README nothing to be
    /// weighed against ([`Self::moves_none_aside`]). It is kept with
    /// what a worker holds of a quest not yet given it, heard again
    /// at the look that finds the wait over
    /// ([`Self::hear_ungiven_holds`]) and waited on until then
    /// ([`Self::waiting`]), so a worker that leaves meanwhile isn't
    /// let go holding the only copy. The log says so once a wait.
    pub(super) fn keep_waiting(
        &mut self,
        id: &str,
        files: &BTreeMap<String, State>,
        from: Option<&str>,
    ) {
        self.says_waiting(id, from);
        self.keep_to_hear(id.to_owned(), files.clone());
    }

    /// Marks that a worker's word of quest `id` is kept while the
    /// quest's record here waits for the copy of `from`, so that
    /// copy's README is waited for once the record has moved
    /// ([`Self::waits_readme`]), and tells the log so once a wait.
    fn says_waiting(&mut self, id: &str, from: Option<&str>) {
        if self.untaken.mark.waited.insert(id.to_owned()) {
            said!(
                "{} holds {id}, whose record here waits to move aside for {}'s copy, so \
                 what it holds of it is asked once that has come",
                self.other,
                from.unwrap_or("another machine"),
            );
        }
    }

    /// Keeps `files`, what a worker says it holds of quest `id`, whose
    /// ledger is there and can't be read for `error`, so nothing it
    /// holds can be weighed against this machine's: to hear at the
    /// first look that finds the ledger read and the quest's record
    /// not waiting ([`Self::hear_ungiven_holds`]) and, of a worker
    /// given the quest to write, waited on until then
    /// ([`Self::waiting`]), so one that leaves meanwhile isn't let go
    /// holding the only copy. The log says so once a wait
    /// ([`Self::says_unread`]). Nothing is kept for a ledger that
    /// isn't there, a quest shared no longer, nor under an id that is
    /// no quest's.
    pub(super) fn keep_unread(
        &mut self,
        id: &str,
        files: &BTreeMap<String, State>,
        error: &io::Error,
    ) {
        if !unread(id, error) {
            return;
        }
        self.says_unread(id, error);
        self.keep_to_hear(id.to_owned(), files.clone());
    }

    /// Tells the log, once a wait, that what a worker holds of quest
    /// `id` is kept while the quest's ledger can't be read for
    /// `error`: from the first failed read that kept a word of it to
    /// the look that finds the ledger read, or the word kept no
    /// longer ([`Self::hear_ungiven_holds`]).
    fn says_unread(&mut self, id: &str, error: &io::Error) {
        if !self.untaken.mark.unread.insert(id.to_owned()) {
            return;
        }
        let then = if self.writes(id) {
            "kept, waited on and asked for"
        } else {
            "kept and heard"
        };
        said!(
            "{} holds {id}, whose ledger is there and can't be read, so what it holds of it \
             is {then} once the ledger reads: {error}",
            self.other
        );
    }

    /// Whether quest `id`, whose record this link kept a worker's
    /// word of while it waited to move aside for a lasting machine's
    /// copy ([`Self::keep_waiting`]), holds no README here: the record
    /// moves at that copy's first file, a journey before a README, so
    /// until the README comes the worker's would be taken with none
    /// to weigh it against.
    pub(super) fn waits_readme(&self, id: &str) -> bool {
        self.untaken.mark.waited.contains(id) && !self.places.has_readme(id)
    }

    /// A worker's Holds of a quest given it, over what it said of the quest
    /// before the give ([`Exchange::ungiven_holds`]), so a file it said
    /// since outranks what it said of that file before.
    pub(super) fn over_ungiven(&mut self, say: Say) -> Say {
        match say {
            Say::Holds { quest, files } if self.worker && self.serves(&quest) => {
                // What it said it changed as a reader, once it writes, under
                // what it said of the quest while it wasn't given it.
                let mut kept = BTreeMap::new();
                if self.untaken.read_holds.contains_key(&quest) && self.writes(&quest) {
                    kept = self.untaken.read_holds.remove(&quest).unwrap_or_default();
                }
                kept.extend(self.ungiven_holds.remove(&quest).unwrap_or_default());
                kept.extend(files);
                Say::Holds { quest, files: kept }
            }
            other => other,
        }
    }

    /// Hears what a worker said it holds of each quest given it since,
    /// and of each whose record here waits for a lasting machine's
    /// copy no longer, that copy's README here
    /// ([`Exchange::ungiven_holds`]), as a live Holds is, answering what
    /// this end asks for of them. One whose hearing fails is kept for the
    /// next look, since that Holds isn't said again until it changes.
    /// One whose ledger is there and can't be read is passed by, its
    /// hearing not tried, and the log told so once a wait
    /// ([`Self::says_unread`]). One a worker writes whose record is
    /// found to wait is passed by too, and that wait marked as a
    /// live word marks it ([`Self::says_waiting`]): a word kept
    /// before the give, or while the ledger couldn't be read, marked
    /// none, and would be heard as the record moved, before the
    /// copy's README. One whose ledger is found gone, its quest
    /// shared here no longer, is let go unheard, and a wait marked
    /// for it ends.
    pub(super) fn hear_ungiven_holds(&mut self) -> Vec<Say> {
        // What a worker said it changed of a quest it only read is
        // heard as it is found given the quest to write, and from
        // then told of anew should that be taken back.
        let read = self.untaken.read_holds.keys();
        let written: Vec<String> = read.filter(|id| self.writes(id)).cloned().collect();
        for quest in written {
            self.told_anew(&quest);
            if let Some(mut files) = self.untaken.read_holds.remove(&quest) {
                files.extend(self.ungiven_holds.remove(&quest).unwrap_or_default());
                self.keep_to_hear(quest, files);
            }
        }
        let kept = &self.ungiven_holds;
        self.untaken.mark.unread.retain(|id| kept.contains_key(id));
        let served: Vec<String> = kept.keys().filter(|id| self.serves(id)).cloned().collect();
        let mut given = Vec::new();
        for id in served {
            let hear = match self.places.waits(&id) {
                Waits::Unread(error) => {
                    self.says_unread(&id, &error);
                    continue;
                }
                Waits::Aside(from) => {
                    if self.writes(&id) {
                        self.says_waiting(&id, from.as_deref());
                    }
                    false
                }
                Waits::No => !self.waits_readme(&id),
                // A quest shared here no longer has no copy to wait
                // for and no ledger to weigh a word against: what was
                // kept of it is let go unheard, and a wait marked for
                // it ends.
                Waits::Gone => {
                    self.ungiven_holds.remove(&id);
                    self.untaken.mark.waited.remove(&id);
                    false
                }
            };
            self.untaken.mark.unread.remove(&id);
            if hear {
                given.push(id);
            }
        }
        let mut wants = Vec::new();
        for quest in given {
            let Some(files) = self.ungiven_holds.remove(&quest) else {
                continue;
            };
            let holds = Say::Holds {
                quest: quest.clone(),
                files: files.clone(),
            };
            match self.heard(holds) {
                Ok(said) => wants.extend(said),
                Err(error) => {
                    said!("hearing what {} holds of {quest}: {error}", self.other);
                    self.ungiven_holds.insert(quest, files);
                }
            }
        }
        wants
    }
}
