//! What a worker given a quest says it holds of this machine's
//! copies, as the quest's ledger keeps it: which copy its next
//! write is built on, and which it holds cut to nothing.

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
}
