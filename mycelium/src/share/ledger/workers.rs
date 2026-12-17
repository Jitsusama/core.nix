//! What a worker given a quest says it holds of this machine's
//! copies, as the quest's ledger keeps it: which copy its next
//! write is built on, and which it holds cut to nothing; and which
//! files of the record only workers ever changed.
//!
//! A file's version counts each machine's changes, and this machine
//! adds one to its own count both as it changes a file and as it
//! takes a worker's copy of one, so the version alone can't tell a
//! file this machine wrote from one it only took. A file held at
//! this machine's count of one beside a worker's was made on that
//! worker and taken once. Past that the ledger keeps, by file, the
//! count each taking of a worker's copy left ([`Ledger::by_workers`]),
//! entered only where the file was only workers' before it: a file
//! held at that very count has not been changed here since. It is
//! kept by file and by no machine, so it follows a session carried
//! from one worker to another.

use std::collections::BTreeMap;

use super::super::settle::State;
use super::super::tree::content;
use super::Ledger;
use super::stretches::Stretches;

/// What a machine holds of a quest's files, by key.
type Files = BTreeMap<String, State>;

impl Ledger {
    /// Enters what `worker`, given the quest to read, said it holds of
    /// `files`, answering whether that changed what the ledger holds of
    /// it. Only a file it holds as this machine holds it, by its content's
    /// hash, is kept, and kept as this machine's own state: the worker
    /// names nothing this machine doesn't hold, and chooses nothing of
    /// what is written. Any other file it names is dropped, so what is
    /// kept of a worker is bounded by what this machine holds, while the
    /// worker itself is kept holding what is left, even nothing.
    ///
    /// A file it says it holds empty, where this machine holds another
    /// copy and the worker last held that very copy, is kept as one it
    /// cut to nothing ([`Ledger::cut_by`]), until it says the file
    /// under another hash: bounded as the rest, by this machine's own
    /// files.
    ///
    /// A worker says so once a file as it takes a quest, and each of
    /// its columns holds every file of the quest by then, so a column
    /// is taken to change only where the word changes it: one it
    /// leaves as it was is neither copied nor compared.
    pub fn read_by(&mut self, worker: &str, files: Files) -> bool {
        let nothing = content(b"").hash;
        let mut changed = !self.read.contains_key(worker);
        if changed {
            self.read.insert(worker.to_owned(), Files::new());
        }
        for (key, state) in files {
            changed |= self.sent_behind(worker, &key, &state);
            let ours = self.files.get(&key);
            let ours = ours.and_then(|ours| Some((ours.hash.clone()?, ours.state())));
            match ours {
                Some((hash, ours)) if Some(&hash) == state.hash.as_ref() => {
                    if self.built_on(worker, &key) != Some(hash.as_str()) {
                        let held_by = self.held_by.entry(worker.to_owned()).or_default();
                        held_by.insert(key.clone(), hash);
                    }
                    changed |= self.uncut(worker, &key);
                    if self.read.get(worker).and_then(|read| read.get(&key)) != Some(&ours) {
                        self.read
                            .entry(worker.to_owned())
                            .or_default()
                            .insert(key, ours);
                        changed = true;
                    }
                }
                ours => {
                    let cut = ours.map(|(hash, _)| hash).filter(|ours| {
                        state.hash.as_ref() == Some(&nothing)
                            && self.built_on(worker, &key) == Some(ours.as_str())
                    });
                    changed |= match cut {
                        Some(ours) => self.cut_from_copy(worker, &key, ours),
                        None => self.uncut(worker, &key),
                    };
                    let read = self.read.get(worker);
                    if read.is_some_and(|read| read.contains_key(&key)) {
                        self.read.entry(worker.to_owned()).or_default().remove(&key);
                        changed = true;
                    }
                }
            }
        }
        if self.cut_by.values().any(Stretches::is_empty) {
            self.cut_by.retain(|_, cut| !cut.is_empty());
        }
        changed
    }

    /// Lets go the copies of file `key` sent `worker` before the one
    /// it names in `state`, answering whether any went: a copy sent
    /// it before the one it names is behind what it holds now, so one
    /// it names after is its own writing.
    fn sent_behind(&mut self, worker: &str, key: &str, state: &State) -> bool {
        let sent = self.sent.get(worker).and_then(|sent| sent.get(key));
        let named = |hash: &String| Some(hash) == state.hash.as_ref();
        let Some(held @ 1..) = sent.and_then(|sent| sent.iter().position(named)) else {
            return false;
        };
        if let Some(sent) = self.sent.get_mut(worker).and_then(|sent| sent.get_mut(key)) {
            sent.drain(..held);
        }
        true
    }

    /// Keeps `worker` as holding file `key` cut to nothing from the
    /// copy of this machine's that hashes to `ours`, answering
    /// whether it wasn't kept so.
    fn cut_from_copy(&mut self, worker: &str, key: &str, ours: String) -> bool {
        if self.cut_from(worker, key) == Some(ours.as_str()) {
            return false;
        }
        let cut_by = self.cut_by.entry(worker.to_owned()).or_default();
        cut_by.insert(key.to_owned(), ours);
        true
    }

    /// Keeps `worker` as holding file `key` cut to nothing no longer,
    /// answering whether it was kept so.
    fn uncut(&mut self, worker: &str, key: &str) -> bool {
        let cut = self.cut_from(worker, key).is_some();
        if cut {
            self.cut_by
                .entry(worker.to_owned())
                .or_default()
                .remove(key);
        }
        cut
    }

    /// The hash of the copy of this machine's that `worker` cut file
    /// `key` to nothing from, where it holds it so
    /// ([`Ledger::cut_by`]).
    #[must_use]
    pub fn cut_from(&self, worker: &str, key: &str) -> Option<&str> {
        let cut = self.cut_by.get(worker)?;
        cut.get(key).map(String::as_str)
    }

    /// Whether `worker` holds file `key` cut to nothing from a copy
    /// of this machine's ([`Ledger::cut_by`]).
    #[must_use]
    pub fn holds_cut(&self, worker: &str, key: &str) -> bool {
        let cut = self.cut_by.get(worker);
        cut.is_some_and(|cut| cut.contains_key(key))
    }

    /// The hash of this machine's copy of file `key` that `worker` last
    /// said it held ([`Self::read_by`]), which is what a write it sends
    /// next was built on: none where it never held one of this machine's.
    #[must_use]
    pub fn built_on(&self, worker: &str, key: &str) -> Option<&str> {
        self.held_by.get(worker)?.get(key).map(String::as_str)
    }

    /// Whether every change `machine`, this one, entered of file `key`
    /// of the record was a worker's copy taken whole: its version
    /// names a machine beside this one, each of them a worker that
    /// wrote the file here ([`Self::written`]), so no other of the
    /// person's machines changed it; and this machine's own count of
    /// it is one, the taking of a file made there, or the count the
    /// last such taking left ([`Self::by_workers`]). A file this
    /// machine made or changed, one another machine sharing the quest
    /// changed, and one held here no longer are none.
    #[must_use]
    pub fn only_workers_changed(&self, key: &str, machine: &str) -> bool {
        let held = self.files.get(key).filter(|entry| entry.hash.is_some());
        let (Some(entry), Some(path)) = (held, key.strip_prefix("record/")) else {
            return false;
        };
        let wrote = |worker: &str| {
            let written = self.written.get(worker);
            written.is_some_and(|written| written.contains_key(path))
        };
        let others = entry.version.machines().filter(|name| *name != machine);
        let mut others = others.peekable();
        let own = entry.version.count_of(machine);
        others.peek().is_some()
            && others.all(wrote)
            && (own == 1 || self.by_workers.get(key) == Some(&own))
    }

    /// Keeps whether file `key` of the record is still only workers'
    /// writing once the copy of a worker given the quest to write,
    /// just written over it here, is entered: where it was so before
    /// ([`Self::only_workers_changed`]), or this machine held no copy
    /// for it to be written over, by the count of `machine`'s, this
    /// one's, that the taking leaves, one past the count it is held
    /// at now; and otherwise by nothing, since a worker's copy over
    /// a file this machine or another changed makes the file no
    /// worker's own. A count of one is told by the version alone.
    pub fn taken_of_a_worker(&mut self, key: &str, machine: &str) {
        let before = self.state_of(key);
        let own = before.hash.is_none() || self.only_workers_changed(key, machine);
        let left = before.version.count_of(machine) + 1;
        if own && left > 1 {
            self.by_workers.insert(key.to_owned(), left);
        } else if self.by_workers.contains_key(key) {
            self.by_workers.remove(key);
        }
    }

    /// Keeps that `worker` holds none of this machine's copies of
    /// file `key`, which went here as that worker removed it: what it
    /// writes at that name next is built on no copy
    /// ([`Self::built_on`]), so it is a file written anew, and the
    /// file gone is no worker's writing to keep a count of.
    pub fn holds_none_of(&mut self, worker: &str, key: &str) {
        if self.built_on(worker, key).is_some()
            && let Some(held) = self.held_by.get_mut(worker)
        {
            held.remove(key);
        }
        if self.by_workers.contains_key(key) {
            self.by_workers.remove(key);
        }
    }
}
