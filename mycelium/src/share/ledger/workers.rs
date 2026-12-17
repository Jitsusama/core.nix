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
    pub fn read_by(&mut self, worker: &str, files: BTreeMap<String, State>) -> bool {
        let before = self.said_by(worker);
        let nothing = content(b"").hash;
        let mut behind = false;
        let read = self.read.entry(worker.to_owned()).or_default();
        for (key, state) in files {
            // A copy sent it before the one it names is behind what it
            // holds now, so one it names after is its own writing.
            let sent = self
                .sent
                .get_mut(worker)
                .and_then(|sent| sent.get_mut(&key));
            let held = sent.as_ref().and_then(|sent| {
                let named = |hash: &String| Some(hash) == state.hash.as_ref();
                sent.iter().position(named)
            });
            if let (Some(sent), Some(held @ 1..)) = (sent, held) {
                sent.drain(..held);
                behind = true;
            }
            let cut_by = self.cut_by.entry(worker.to_owned()).or_default();
            match self.files.get(&key) {
                Some(ours) if ours.hash.is_some() && ours.hash == state.hash => {
                    if let Some(hash) = &ours.hash {
                        self.held_by
                            .entry(worker.to_owned())
                            .or_default()
                            .insert(key.clone(), hash.clone());
                    }
                    cut_by.remove(&key);
                    read.insert(key, ours.state());
                }
                ours => {
                    let built_on = self.held_by.get(worker).and_then(|held| held.get(&key));
                    let cut = ours.and_then(|ours| ours.hash.as_ref()).filter(|ours| {
                        state.hash.as_ref() == Some(&nothing) && built_on == Some(*ours)
                    });
                    match cut {
                        Some(ours) => cut_by.insert(key.clone(), ours.clone()),
                        None => cut_by.remove(&key),
                    };
                    read.remove(&key);
                }
            }
        }
        self.cut_by.retain(|_, cut| !cut.is_empty());
        behind || self.said_by(worker) != before
    }

    /// What the ledger keeps of what `worker` said it holds: the files
    /// it holds as this machine does, and those it holds cut to nothing.
    fn said_by(&self, worker: &str) -> (Option<Files>, Option<BTreeMap<String, String>>) {
        (
            self.read.get(worker).cloned(),
            self.cut_by.get(worker).cloned(),
        )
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
